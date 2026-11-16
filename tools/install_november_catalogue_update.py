"""Plan/apply the reviewed additions, BASE talent corrections and set mechanics, preserving user data.

The package API provides a consistent backup and conservative transaction. This driver
adds task-specific pre/post checks; it never writes SQLite directly except for an isolated
snapshot made with sqlite3.backup. --apply is explicit; default operation is read-only.
"""
import argparse
from contextlib import closing
from copy import deepcopy
import hashlib
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import tempfile

from ninja_semantics import interpret_opening_attributes

REPO=Path(__file__).resolve().parents[1]
CLI=REPO/'target/debug/persistence.exe'
ADDED={'ninja:source_1560725954488172585','ninja:source_1570387175424528445',
       'equipment_set:legendary','equipment_set:warlord','accessory_set:legendary','accessory_set:warlord'}
# Reviewed before/after pairs for complete persisted definitions. Checking both
# sides also protects a locally edited set and the --package override.
SET_MECHANICS_UPDATES = {
    'accessory_set:susano': ('c9f055b8f2e5de2472cc632c70f6e6a6db4247ac06eecae42c2f870705e20a6e',
                             'aed02560cdfe8feb6e5e89415eddd979afe06318b61a0d9bc816db677155ab21'),
    'equipment_set:crystalys': ('2aa29ad0d59c7cf04d5b069c9df438843818fd63d5a20c45fd06c22a9da960b2',
                               'd6e0a89d1e9282ac443d7fa67925760684c42751077de46c88882b18bc83476b'),
}


def document_digest(doc):
    canonical = json.dumps(doc, sort_keys=True, ensure_ascii=False, separators=(',', ':'))
    return hashlib.sha256(canonical.encode('utf-8')).hexdigest()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def inspect(path):
    with closing(sqlite3.connect(path.as_uri()+'?mode=ro',uri=True)) as c:
        docs={r[0]:json.loads(r[1]) for r in c.execute('select id,document from catalogue_content')}
        counts=dict(c.execute('select kind,count(*) from catalogue_content group by kind'))
        revision=c.execute('select revision from catalogue_revision').fetchone()[0]
        assets=c.execute('select count(*) from catalogue_assets').fetchone()[0]
    return docs,dict(counts=counts,definitions=len(docs),revision=revision,assets=assets)


def run(command,database,package):
    result=subprocess.run([str(CLI),command,str(database),'catalogue.json',str(package)],
                          capture_output=True,text=True,encoding='utf-8',check=True)
    return json.loads(result.stdout)


def main():
    p=argparse.ArgumentParser()
    p.add_argument('--database',type=Path,required=True)
    p.add_argument('--package',type=Path,default=REPO/'data/intake/2026-11-13-update/package')
    p.add_argument('--report',type=Path,required=True)
    p.add_argument('--snapshot-dir',type=Path)
    p.add_argument('--apply',action='store_true')
    args=p.parse_args()
    database=args.database.resolve(strict=True)
    package=args.package.resolve(strict=True)
    report=args.report.resolve()
    report.parent.mkdir(parents=True,exist_ok=True)
    if not report.is_relative_to(REPO):
        raise ValueError('Report must stay in the workspace')
    if args.snapshot_dir:
        target=args.snapshot_dir.resolve()
        if not target.is_relative_to(REPO) or target.exists():
            raise ValueError('Snapshot must be a new directory inside the workspace')
        target.mkdir(parents=True)
        with sqlite3.connect(database.as_uri()+'?mode=ro',uri=True) as source:
            with sqlite3.connect(target/'catalogue.sqlite') as dest:
                source.backup(dest)
        user=database.with_name('user-data.sqlite')
        if user.is_file():
            shutil.copyfile(user,target/'user-data.sqlite')
        # Media are immutable; link the validated package files into the isolated profile.
        assets=json.loads((package/'assets.json').read_text(encoding='utf-8'))['assets']
        for asset in assets:
            source=package/'assets'/asset['relative_path']
            dest=target/'assets'/asset['relative_path']
            dest.parent.mkdir(parents=True,exist_ok=True)
            if dest.exists():
                if digest(source)!=digest(dest):
                    raise ValueError('Conflicting media at '+str(dest))
                continue
            try: os.link(source,dest)
            except OSError: shutil.copyfile(source,dest)
        database=(target/'catalogue.sqlite').resolve()
    old,before=inspect(database)
    user=database.with_name('user-data.sqlite')
    before_user=digest(user)
    plan=run('plan-package',database,package)
    expected={f'content:{i}' for i in ADDED-set(old)}
    additions={i for i in plan['added'] if i.startswith('content:')}
    corrections={}
    # Compare the complete proposed documents before writing to the installed profile.
    # Use the package API in both databases so their serialized defaults match.
    if plan['updated'] and not plan['conflicts']:
        with tempfile.TemporaryDirectory(dir=report.parent) as directory:
            preview=Path(directory)/'catalogue.sqlite'
            run('apply-package',preview,package)
            proposed,_=inspect(preview)
        for key in plan['updated']:
            ident=key.removeprefix('content:')
            doc=old.get(ident)
            if ident in SET_MECHANICS_UPDATES and doc and ident in proposed:
                if (document_digest(doc), document_digest(proposed[ident])) == SET_MECHANICS_UPDATES[ident]:
                    corrections[ident] = proposed[ident]
            if doc and doc['kind']=='ninja_definition':
                normalized=deepcopy(doc)
                interpret_opening_attributes(normalized['talent'])
                if normalized!=doc and proposed.get(ident)==normalized:
                    corrections[ident]=normalized
    if plan['conflicts'] or set(plan['updated'])!={f'content:{i}' for i in corrections} or additions!=expected:
        report.write_text(json.dumps(dict(status='REFUSED',plan=plan),indent=2)+'\n',encoding='utf-8')
        raise ValueError('Package plan disagrees with the reviewed additions, BASE talents or set mechanics; see report')
    result=dict(database=str(database),package=str(package),applied=False,before=before,
                user_data_before_sha256=before_user,plan=plan)
    if args.apply:
        result['changes']=run('apply-package',database,package)
        after_docs,result['after']=inspect(database)
        if set(after_docs)!=set(old)|ADDED:
            raise ValueError('Unexpected content identities after import')
        changed=[i for i,d in old.items() if after_docs[i]!=corrections.get(i,d)]
        if changed:
            raise ValueError('Prior content changed: '+str(changed))
        result['prior_definitions_unchanged']=len(old)-len(corrections)
        result['corrected_base_talents']=sum(i.startswith('ninja:') for i in corrections)
        result['updated_set_mechanics']=sorted(SET_MECHANICS_UPDATES.keys() & corrections.keys())
        result['applied']=True
        result['user_data_after_sha256']=digest(user)
        if result['user_data_after_sha256']!=before_user:
            raise ValueError('User-data bytes changed')
        before_repeat=digest(database)
        repeat=run('apply-package',database,package)
        if repeat['added'] or repeat['updated'] or repeat['conflicts'] or digest(database)!=before_repeat:
            raise ValueError('Repeat was not an identical no-op')
        result['repeat_is_byte_identical_noop']=True
    result['status']='PASS'
    report.write_text(json.dumps(result,indent=2)+'\n',encoding='utf-8')
    print(json.dumps({k:v for k,v in result.items() if k not in ['plan','changes']},indent=2))
    print('Added definitions:',sorted(additions))


if __name__=='__main__':
    main()
