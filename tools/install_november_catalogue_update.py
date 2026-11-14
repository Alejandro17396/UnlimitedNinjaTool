"""Plan/apply the six reviewed additions, preserving prior content and user data.

The package API provides a consistent backup and conservative transaction. This driver
adds task-specific pre/post checks; it never writes SQLite directly except for an isolated
snapshot made with sqlite3.backup. --apply is explicit; default operation is read-only.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess

REPO=Path(__file__).resolve().parents[1]
CLI=REPO/'target/debug/persistence.exe'
ADDED={'ninja:source_1560725954488172585','ninja:source_1570387175424528445',
       'equipment_set:legendary','equipment_set:warlord','accessory_set:legendary','accessory_set:warlord'}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def inspect(path):
    with sqlite3.connect(path.as_uri()+'?mode=ro',uri=True) as c:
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
    if plan['conflicts'] or plan['updated'] or additions!=expected:
        report.write_text(json.dumps(dict(status='REFUSED',plan=plan),indent=2)+'\n',encoding='utf-8')
        raise ValueError('Plan must add exactly the missing reviewed definitions with no updates or conflicts; see report')
    result=dict(database=str(database),package=str(package),applied=False,before=before,
                user_data_before_sha256=before_user,plan=plan)
    if args.apply:
        result['changes']=run('apply-package',database,package)
        after_docs,result['after']=inspect(database)
        if set(after_docs)!=set(old)|ADDED:
            raise ValueError('Unexpected content identities after import')
        changed=[i for i,d in old.items() if after_docs[i]!=d]
        if changed:
            raise ValueError('Prior content changed: '+str(changed))
        result['prior_definitions_unchanged']=len(old)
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
