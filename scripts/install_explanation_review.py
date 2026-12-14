"""Install the opt-in explanation experiment without overwriting unknown edits."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil

BASE_ADAPTER = '7efdc110e309ef59137853ec010ce1226d25c06cdebfda5bebd15e8f71e960a5'

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def install(source, repo, evidence):
    names = ['adam_reasoner.py', 'explanation_consistency.py']
    adapter = repo / 'scripts/adam_reasoner.py'
    before = digest(adapter)
    if before not in (BASE_ADAPTER, digest(source / 'adam_reasoner.py')):
        raise ValueError('Unknown installed adapter; preserve and review its edits')
    for name in names[1:] + ['llama_runtime.py', 'adam_reasoner_llama.py']:
        target = repo / 'scripts' / name
        if target.exists() and digest(target) != digest(source / name):
            raise ValueError('Unknown installed file: ' + name)
        if name in ['llama_runtime.py', 'adam_reasoner_llama.py'] and not target.exists():
            raise ValueError('Missing runtime: ' + name)
    evidence.mkdir(parents=True, exist_ok=False)
    shutil.copy2(adapter, evidence / 'adam_reasoner-before.py')
    for name in names:
        shutil.copy2(source / name, repo / 'scripts' / name)
    report = {'before_adapter_sha256': before,
              'installed_sha256': {name: digest(repo / 'scripts' / name) for name in names},
              'prompt_default': 'baseline; arithmetic-reference requires explicit opt-in',
              'release_policy': 'unchanged; prose checker is a limited review signal'}
    (evidence / 'installation.json').write_text(json.dumps(report, indent=2) + '\n')
    return report

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo',type=Path,default=Path.cwd())
    parser.add_argument('--evidence-dir',type=Path,required=True)
    args=parser.parse_args()
    print(json.dumps(install(Path(__file__).resolve().parent,args.repo.resolve(),args.evidence_dir),indent=2))

if __name__=='__main__':
    main()
