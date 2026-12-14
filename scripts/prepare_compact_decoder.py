#!/usr/bin/env python3
"""Build and exercise the opt-in compact decoder in the pinned llama.cpp checkout."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

PACKAGE = Path(__file__).resolve().parent.parent
SOURCE_FILE = 'common/json-schema-to-grammar.cpp'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def prepare_source(source, hashes):
    revision = subprocess.check_output(['git', '-C', str(source), 'rev-parse', 'HEAD'], text=True).strip()
    if not revision.startswith(hashes['base_commit_prefix']):
        raise ValueError('Unexpected llama.cpp revision; preserve the checkout and stop')
    changed = subprocess.check_output(['git', '-C', str(source), 'diff', '--name-only', 'HEAD'], text=True).splitlines()
    if set(changed) - {SOURCE_FILE}:
        raise ValueError('Other tracked llama.cpp modifications exist; preserve them and stop')
    path = source / SOURCE_FILE
    current = digest(path)
    if current == hashes['original_source_sha256']:
        patch = PACKAGE / 'patches/llama-b1b770d90-compact-json.patch'
        subprocess.run(['git', '-C', str(source), 'apply', '--check', str(patch)], check=True)
        subprocess.run(['git', '-C', str(source), 'apply', str(patch)], check=True)
    elif current != hashes['patched_source_sha256']:
        raise ValueError('Unexpected schema-converter bytes; no file was overwritten')
    if digest(path) != hashes['patched_source_sha256']:
        raise ValueError('Patched source checksum mismatch')
    return revision


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--llama-source', type=Path, required=True)
    parser.add_argument('--evidence-dir', type=Path, required=True)
    parser.add_argument('--cmake', default='cmake')
    args = parser.parse_args()
    source = args.llama_source.expanduser().resolve()
    evidence = args.evidence_dir.resolve()
    evidence.mkdir(parents=True, exist_ok=False)
    hashes = json.loads((PACKAGE / 'tests/compact-decoder/source-hashes.json').read_text())
    report = {'status': 'incomplete', 'formatting_scope': 'Optional whitespace outside JSON strings only'}
    (evidence / 'build-report.json').write_text(json.dumps(report, indent=2) + '\n')
    env = dict(os.environ)
    env.pop('VERI_ADAM_COMPACT_JSON', None)

    def run(name, command, test_env=None):
        print(name, flush=True)
        with (evidence / (name + '.txt')).open('w') as log:
            result = subprocess.run(command, stdout=log, stderr=subprocess.STDOUT, env=test_env or env)
        if result.returncode:
            raise RuntimeError(f'{name} failed ({result.returncode}); inspect {evidence / (name + ".txt")}')

    try:
        report['llama_source_commit'] = prepare_source(source, hashes)
        report['schema_converter_sha256'] = digest(source / SOURCE_FILE)
        build = source / 'build-veri-adam-compact'
        run('configure', [args.cmake, '-S', str(PACKAGE / 'tests/compact-decoder'), '-B', str(build),
                          '-DLLAMA_SOURCE_DIR=' + str(source), '-DCMAKE_BUILD_TYPE=Release',
                          '-DGGML_NATIVE=ON', '-DGGML_CUDA=OFF', '-DGGML_VULKAN=OFF',
                          '-DGGML_METAL=OFF', '-DLLAMA_OPENSSL=OFF'])
        targets = ['adam-compact-json-check', 'llama-server', 'test-json-schema-to-grammar',
                   'test-grammar-parser', 'test-grammar-integration']
        run('build', [args.cmake, '--build', str(build), '--target', *targets, '-j', '2'])
        binary = build / 'bin'
        schema = PACKAGE / 'tests/compact-decoder/schema.json'
        cases = PACKAGE / 'tests/compact-decoder/cases.json'
        run('decoder-default', [str(binary / 'adam-compact-json-check'), str(schema), str(cases)])
        run('decoder-compact', [str(binary / 'adam-compact-json-check'), str(schema), str(cases)],
            {**env, 'VERI_ADAM_COMPACT_JSON': '1'})
        for target in targets[2:]:
            run(target, [str(binary / target)])
        report.update(status='passed', server=str(binary / 'llama-server'),
                      server_sha256=digest(binary / 'llama-server'),
                      runtime_files_sha256={p.name: digest(p) for p in sorted(binary.iterdir())
                                            if p.is_file() and (p.name == 'llama-server'
                                                                 or '.so' in p.name or '.dylib' in p.name)},
                      native_cases_per_mode=len(json.loads(cases.read_text())),
                      checks='default and compact native membership cases; three upstream regression binaries',
                      https='Disabled in this local-only build; model is a separately checksum-verified local file',
                      assurance='Source/binary hashes and local tests, not runtime attestation or Pi performance validation')
        print('Decoder tests passed. Server:', report['server'], flush=True)
    except Exception as error:
        report['error'] = str(error)
        raise
    finally:
        (evidence / 'build-report.json').write_text(json.dumps(report, indent=2) + '\n')


if __name__ == '__main__':
    main()
