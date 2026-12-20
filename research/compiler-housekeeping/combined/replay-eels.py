import importlib.metadata as md
import json
import sys
from pathlib import Path
sys.path.insert(0, str(Path.cwd() / 'research/eels-cancun'))
from run_frame import run_frame
spec = md.distribution('ethereum-execution')
assert spec.version == '2.19.0'
assert json.loads(spec.read_text('direct_url.json'))['vcs_info']['commit_id'] == 'd15ecf40062fcfe20d23b7b5ff1c078bcbe251c3'
print('EELS', spec.version, 'd15ecf40062fcfe20d23b7b5ff1c078bcbe251c3')
prefix = '60076007600290018060010310151980176001166001146002115f127f0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f201760411b60011c819060015250'
mem = bytes.fromhex('00090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f210000000000000000' + '00'*63)
for suffix, gas, error, pc, stack, extent in [
    ('5a60415ff3',110,'NoneType',78,[7,8],96),
    ('5a60415ff3',109,'OutOfGasError',78,[7,7],64),
    ('5a',102,'NoneType',75,[7,0],64),
    ('5a00',102,'NoneType',76,[7,0],64),
    ('1b',102,'StackUnderflowError',74,[],64),
    ('1b',103,'StackUnderflowError',74,[],64),
    ('1c',102,'StackUnderflowError',74,[],64),
    ('1c',103,'StackUnderflowError',74,[],64),
]:
    e = run_frame(bytes.fromhex(prefix+suffix), gas)
    assert (type(e.error).__name__, int(e.pc), int(e.gas_left), list(map(int,e.stack)), bytes(e.memory), bytes(e.output)) == (error,pc,0,stack,mem[:extent],mem[:65] if gas==110 else b'')
    print(prefix + suffix, gas, type(e.error).__name__, int(e.pc), int(e.gas_left),
          list(map(int, e.stack)), f"memory={bytes(e.memory).hex()}",
          f"output={bytes(e.output).hex()}")
ascending = '0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f20'
word42 = (42).to_bytes(32, 'big')
for code, gas, error, remaining, stack, expected_memory, output in [
    ('60005100',9,'NoneType',0,[0],bytes(32),b''),
    ('60005100',8,'OutOfGasError',0,[],bytes(0),b''),
    ('60015100',12,'NoneType',0,[0],bytes(64),b''),
    ('601f5100',12,'NoneType',0,[0],bytes(64),b''),
    ('60205100',12,'NoneType',0,[0],bytes(64),b''),
    ('60215100',15,'NoneType',0,[0],bytes(96),b''),
    ('602a5f5260015100',20,'NoneType',0,[10752],word42+bytes(32),b''),
    ('602a5f5260015100',19,'OutOfGasError',0,[],word42,b''),
    ('7f'+ascending+'5f525f5100',16,'NoneType',0,[int(ascending,16)],bytes.fromhex(ascending),b''),
    ('51',2,'StackUnderflowError',0,[],b'',b''),
    ('51',3,'StackUnderflowError',0,[],b'',b''),
    ('6000515a00',20,'NoneType',9,[0,9],bytes(32),b''),
    ('60005160001400',15,'NoneType',0,[1],bytes(32),b''),
    ('600051600701801400',21,'NoneType',0,[1],bytes(32),b''),
    ('602a5f5260015160205ff3',25,'NoneType',0,[10752],word42+bytes(32),word42),
]:
    e = run_frame(bytes.fromhex(code), gas)
    actual = (type(e.error).__name__,int(e.gas_left),list(map(int,e.stack)),bytes(e.memory),bytes(e.output))
    print(code, gas, actual[:3], int(e.pc), f"memory={actual[3].hex()}", f"output={actual[4].hex()}")
    assert actual == (error,remaining,stack,expected_memory,output)
print('23/23 EELS replay rows matched')
