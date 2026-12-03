"""Offline dependency change review when a hosted dependency graph is unavailable.

Checks exact direct pins, immutable registry checksums and npm integrity/origins.
Vulnerability review is separately enforced by strict cargo/npm audits in CI.
"""
from __future__ import annotations
import argparse
import json
import re
import subprocess
from pathlib import Path
import tomllib

ROOT=Path(__file__).resolve().parents[1]


def require(condition,message):
    if not condition:
        raise ValueError(message)


def review(cargo_manifest,npm_manifest,old_cargo,new_cargo,old_npm,new_npm):
    for name,entry in cargo_manifest.get('workspace',{}).get('dependencies',{}).items():
        if isinstance(entry,str):
            version=entry
        else:
            require('git' not in entry,f'{name}: git dependency requires a separate source review')
            if 'path' in entry:
                continue
            version=entry.get('version','')
        require(re.fullmatch(r'=\d+\.\d+\.\d+(?:[-+][A-Za-z0-9.-]+)?',version),f'{name}: direct Cargo dependency must be exactly pinned')
    for name,version in {**npm_manifest.get('dependencies',{}),**npm_manifest.get('devDependencies',{})}.items():
        require(re.fullmatch(r'\d+\.\d+\.\d+(?:[-+][A-Za-z0-9.-]+)?',version),f'{name}: direct npm dependency must be exactly pinned')
    def packages(lock):
        result={}
        for package in lock.get('package',[]):
            key=(package['name'],package['version'],package.get('source','workspace'))
            require(key not in result,f'duplicate lock identity: {key}')
            if 'source' in package:
                require(package['source']=='registry+https://github.com/rust-lang/crates.io-index',f'unreviewed registry: {key}')
                require(re.fullmatch('[a-f0-9]{64}',package.get('checksum','')),f'missing/invalid immutable checksum: {key}')
            result[key]=package.get('checksum')
        return result
    old,new=packages(old_cargo),packages(new_cargo)
    for key in old.keys()&new.keys():
        require(old[key]==new[key],f'immutable crate checksum changed: {key}')
    before,after=old_npm.get('packages',{}),new_npm.get('packages',{})
    for path,package in after.items():
        if not path:
            continue
        require(package.get('resolved','').startswith('https://registry.npmjs.org/'),f'unreviewed npm registry: {path}')
        require(re.fullmatch(r'sha512-[A-Za-z0-9+/=]+',package.get('integrity','')),f' npm integrity missing: {path}')
        previous=before.get(path)
        if previous and previous.get('version')==package.get('version'):
            require(previous.get('integrity')==package.get('integrity'),f'immutable npm integrity changed: {path}')
    return {'cargo_added':[list(k) for k in sorted(new.keys()-old.keys())],'cargo_removed':[list(k) for k in sorted(old.keys()-new.keys())],'npm_added':sorted(after.keys()-before.keys()),'npm_removed':sorted(before.keys()-after.keys()),'exact_direct_pins':'PASS','immutable_checksums':'PASS','approved_registry_origins':'PASS','vulnerability_audits':'REQUIRED_SEPARATE_CI_JOB','hosted_graph_required':False}


def main():
    parser=argparse.ArgumentParser();parser.add_argument('--base',required=True);args=parser.parse_args()
    require(re.fullmatch('[a-f0-9]{40}',args.base),'base must be an exact commit SHA')
    subprocess.run(['git','cat-file','-e',args.base+'^{commit}'],check=True,cwd=ROOT)
    def old(path,parse):
        r=subprocess.run(['git','show',args.base+':'+path],capture_output=True,text=True,cwd=ROOT)
        return parse(r.stdout) if r.returncode==0 else {}
    report=review(tomllib.loads((ROOT/'Cargo.toml').read_text()),json.loads((ROOT/'package.json').read_text()),old('Cargo.lock',tomllib.loads),tomllib.loads((ROOT/'Cargo.lock').read_text()),old('package-lock.json',json.loads),json.loads((ROOT/'package-lock.json').read_text()))
    print(json.dumps({'base':args.base,**report},indent=2))


if __name__=='__main__':
    main()
