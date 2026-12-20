import json
from pathlib import Path
import subprocess
import sys

repo = Path(sys.argv[1]).resolve()
out = Path(sys.argv[2]).resolve()
out.mkdir()
build = subprocess.run(['cargo','build','--frozen','-p','ferreth-compiler','--lib','--message-format=json'], cwd=repo, text=True, stdout=subprocess.PIPE,check=True)
libraries = {}
for line in build.stdout.splitlines():
    message = json.loads(line)
    if message.get('reason') == 'compiler-artifact':
        name = message['target']['name']
        for path in message['filenames']:
            if path.endswith('.rlib') and name in ('ferreth_compiler','alloy_primitives'):
                libraries[name] = Path(path)
assert set(libraries) == {'ferreth_compiler','alloy_primitives'}
args = ['rustc','--edition=2021',str(Path(__file__).with_name('wrapper-coverage.rs')),'-L',f"dependency={libraries['alloy_primitives'].parent}"]
for name,path in libraries.items():
    args.extend(['--extern',f'{name}={path}'])
binary = out/'observe'
subprocess.run([*args,'-o',str(binary)],cwd=repo,check=True)
with (out/'observations.txt').open('x') as result:
    subprocess.run([str(binary)],cwd=out,stdout=result,check=True,stdin=subprocess.DEVNULL)
assert len((out/'observations.txt').read_text().splitlines()) == 23
