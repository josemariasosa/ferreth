"""Reproduce the 19 individual AUD-008 observations at a selected checkout."""
import os
from pathlib import Path
import re
import subprocess
import sys

repo = Path(sys.argv[1]).resolve()
output = Path(sys.argv[2]).resolve()
output.mkdir()
specimens = re.findall(r'^        name: "([a-z0-9_]+)",$', (repo / 'crates/ferreth-compiler/tests/aud008_abyss.rs').read_text(), re.MULTILINE)
assert len(specimens) == 19
with (output/'observations.txt').open('x') as observations:
    for name in specimens:
        command = ['cargo','test','--frozen','-p','ferreth-compiler','--test','aud008_abyss','--','--ignored','--exact','specimen_child','--nocapture','--test-threads=1']
        logfile = output / f'{name}.log'
        with logfile.open('w') as log:
            subprocess.run(command,cwd=repo,env={**os.environ,'AUD008_CASE':name},stdin=subprocess.DEVNULL,stdout=log,stderr=subprocess.STDOUT,check=True)
        result = logfile.read_text()
        lines = re.findall(r'(?:^|(?<= \.\.\. ))(?:case=|result=|x[56]=|final_dram_byte=).*',result,re.MULTILINE)
        assert lines and lines[0].startswith(f'case={name} '), name
        assert 'test result: ok. 1 passed; 0 failed; 0 ignored' in result, name
        if name != specimens[0]:
            observations.write('\n')
        observations.write('\n'.join(lines) + '\n')
        print(name, 'pass', flush=True)
print('19 AUD-008 child observations captured')
