#!/usr/bin/env python3
"""One monitored Pi pilot, with isolated server lifecycle and immutable prior runs."""
import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import threading
import time
import urllib.request

MODEL_SHA256 = 'ac2d97712095a558e31573f62f466a3f9d93990898b0ec79d7c974c1780d524a'
ADAPTER_SHA256 = 'cf6d678fbbb45a4191b04b49dede53844df29262b39a1a66f2115a0d8e5950e4'
CHECKER_SHA256 = '14042d35d70f4a7c6afe66e6fe888a03dac028509c7a2ad3bec3d318503aaff6'


def digest(path):
    result = hashlib.sha256()
    with path.open('rb') as source:
        for block in iter(lambda: source.read(1024 * 1024), b''):
            result.update(block)
    return result.hexdigest()


def formatting_whitespace(text):
    quoted = escaped = False
    for char in text:
        if quoted:
            if escaped:
                escaped = False
            elif char == '\\':
                escaped = True
            elif char == '"':
                quoted = False
        elif char == '"':
            quoted = True
        elif char in ' \t\r\n':
            return True
    return False


def verify_runtime(build):
    if build.get('status') != 'passed':
        raise ValueError('Decoder build/tests did not pass')
    server = Path(build['server'])
    files = build.get('runtime_files_sha256') or {}
    if server.name not in files:
        raise ValueError('Build report lacks tested runtime file hashes')
    for name, expected in files.items():
        if Path(name).name != name or digest(server.parent / name) != expected:
            raise ValueError('Runtime executable/library differs from tested build: ' + name)
    if digest(server) != build['server_sha256']:
        raise ValueError('Server binary differs from tested build')
    return server


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--run', type=Path, required=True)
    parser.add_argument('--measurements', type=Path, required=True)
    parser.add_argument('--build-report', type=Path, required=True)
    parser.add_argument('--model', type=Path, default=Path.home() / 'models/Qwen3-0.6B-Q4_K_M.gguf')
    parser.add_argument('--explanation-review', action='store_true',
                        help='Opt in to arithmetic-reference prompt and limited prose review; not a release gate')
    args = parser.parse_args()
    repo = Path.cwd()
    run, measurements = args.run.resolve(), args.measurements.resolve()
    model = args.model.expanduser().resolve()
    build = json.loads(args.build_report.read_text())
    server = verify_runtime(build)
    if digest(repo / 'scripts/adam_reasoner.py') != ADAPTER_SHA256:
        raise ValueError('Unexpected reasoner adapter; preserve the file and review its provenance')
    if args.explanation_review and digest(repo / 'scripts/explanation_consistency.py') != CHECKER_SHA256:
        raise ValueError('Unexpected explanation checker')
    if digest(model) != MODEL_SHA256:
        raise ValueError('GGUF checksum mismatch')
    if run.exists() or measurements.exists():
        raise ValueError('Use fresh run and measurement paths; existing evidence was not overwritten')
    with socket.socket() as probe:
        probe.settimeout(2)
        if probe.connect_ex(('127.0.0.1', 8081)) == 0:
            raise ValueError('Port 8081 is occupied; stop the existing model server first')
    measurements.mkdir(parents=True)
    env = {**os.environ, 'VERI_ADAM_COMPACT_JSON': '1', 'VERI_ADAM_GGUF': str(model),
           'VERI_ADAM_MODEL_SHA256': MODEL_SHA256}
    env.pop('VERI_ADAM_EXPLANATION_REVIEW', None)
    if args.explanation_review:
        env['VERI_ADAM_EXPLANATION_REVIEW'] = '1'
    server_args = [str(server), '-m', str(model), '--alias', 'qwen3:0.6b', '--host', '127.0.0.1',
                   '--port', '8081', '--ctx-size', '4096', '--threads', '2', '--threads-batch', '3',
                   '--parallel', '1', '--batch-size', '128', '--ubatch-size', '128', '--n-gpu-layers', '0',
                   '--jinja', '--chat-template-kwargs', '{"enable_thinking":false}', '--no-context-shift', '--no-ui']
    state = {'kind': 'synthetic-compact-decoder-pilot', 'run': str(run), 'model_sha256': MODEL_SHA256,
             'adapter_sha256': ADAPTER_SHA256, 'decoder_build': build, 'server_command': server_args,
             'decoder_environment': {'VERI_ADAM_COMPACT_JSON': '1'},
             'status': 'incomplete', 'scope': 'No history service, physical sensors or actuation; unchanged event deadline and quorum'}
    state['explanation_review_enabled'] = args.explanation_review
    state['prompt_variant'] = 'arithmetic-reference/v1' if args.explanation_review else 'baseline'
    if args.explanation_review:
        state['explanation_checker_sha256'] = CHECKER_SHA256
    state['adapter_source_sha256'] = {
        name: digest(repo / 'scripts' / name) for name in [
            'adam_reasoner.py', 'llama_runtime.py', 'adam_reasoner_llama.py']}
    for name, command in [('source-commit', ['git', 'rev-parse', 'HEAD']),
                          ('source-status', ['git', 'status', '--short']), ('source-diff', ['git', 'diff'])]:
        result = subprocess.run(command, capture_output=True, text=True, check=True)
        (measurements / (name + '.txt')).write_text(result.stdout)
    (measurements / 'build-report.json').write_text(json.dumps(build, indent=2) + '\n')
    stop = threading.Event()
    worker = None
    process = None
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))

    def inventory(name):
        with (measurements / name).open('w') as output:
            subprocess.run(['python3', 'scripts/pi_inventory.py'], stdout=output, check=True, env=env)

    def sample():
        commands = {'temperature': ['vcgencmd', 'measure_temp'], 'flags': ['vcgencmd', 'get_throttled'],
                    'clock': ['vcgencmd', 'measure_clock', 'arm'],
                    'server_resources': ['ps', '-C', 'llama-server', '-o', 'pid,rss,pcpu,time,args'],
                    'memory': ['free', '-m']}
        with (measurements / 'resource-samples.jsonl').open('w') as log:
            while not stop.is_set():
                row = {'utc': datetime.datetime.now(datetime.timezone.utc).isoformat(), 'monotonic': time.monotonic()}
                for key, command in commands.items():
                    try:
                        result = subprocess.run(command, capture_output=True, text=True, timeout=2)
                        row[key] = {'exit': result.returncode, 'stdout': result.stdout.strip(), 'stderr': result.stderr.strip()}
                    except Exception as error:
                        row[key] = {'error': str(error)}
                log.write(json.dumps(row) + '\n'); log.flush()
                stop.wait(2)

    try:
        with (measurements / 'server-console.txt').open('w') as log:
            process = subprocess.Popen(['/usr/bin/time', '-v', '-o', str(measurements / 'server-process.txt'),
                                        *server_args], stdout=log, stderr=subprocess.STDOUT, env=env, start_new_session=True)
        deadline = time.monotonic() + 90
        while True:
            if process.poll() is not None:
                raise RuntimeError('Server exited during startup; inspect server-console.txt')
            try:
                with opener.open('http://127.0.0.1:8081/health', timeout=2) as response:
                    if json.load(response).get('status') == 'ok':
                        break
            except Exception:
                pass
            if time.monotonic() >= deadline:
                raise RuntimeError('Server startup health check did not pass')
            time.sleep(1)
        inventory('before.json')
        worker = threading.Thread(target=sample, daemon=True); worker.start()
        print('Running synthetic agents; results will appear after completion.', flush=True)
        with (measurements / 'agents-console.txt').open('w') as log:
            result = subprocess.run(['/usr/bin/time', '-v', '-o', str(measurements / 'agents-process.txt'),
                                     'target/release/veri-adam', 'adam-agent-run', str(run), 'llama'],
                                    stdout=log, stderr=subprocess.STDOUT, env=env)
        state['agent_exit'] = result.returncode
        inventory('after.json')
        print((measurements / 'agents-console.txt').read_text(), flush=True)
        if (run / 'agent-run.json').exists():
            state['completed_response_formatting'] = []
            for row in json.loads((run / 'agent-run.json').read_text()):
                for attempt in (row.get('stage') or {}).get('attempts', []):
                    response = attempt.get('response')
                    if response:
                        state['completed_response_formatting'].append({
                            'event': row['event']['event_id'],
                            'formatting_whitespace_observed': formatting_whitespace(response['raw_response'])})
        state['status'] = 'reports_produced' if result.returncode == 0 else 'agent_command_failed'
        print('This status is not six-case acceptance. Inspect proof, authorization, deadlines and model reasoning.', flush=True)
    except BaseException as error:
        state['error'] = str(error)
        raise
    finally:
        stop.set()
        if worker:
            worker.join(timeout=12)
        if process and process.poll() is None:
            os.killpg(process.pid, signal.SIGINT)
            try:
                process.wait(timeout=15)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGTERM)
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL); process.wait()
        state['server_exit'] = process.returncode if process else None
        (measurements / 'pilot-runner.json').write_text(json.dumps(state, indent=2) + '\n')
        print('Measurements:', measurements, flush=True)
    return state.get('agent_exit', 1)


if __name__ == '__main__':
    raise SystemExit(main())
