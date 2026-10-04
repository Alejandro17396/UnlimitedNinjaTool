"""Six-batch maintenance driver. Read-only plan by default; --apply installs a reviewed package."""
import argparse
import hashlib
import json
from pathlib import Path
import sqlite3
import subprocess


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--database', type=Path, required=True)
    parser.add_argument('--package', type=Path, required=True)
    parser.add_argument('--user-data', type=Path)
    parser.add_argument('--report', type=Path, required=True)
    parser.add_argument('--apply', action='store_true')
    args = parser.parse_args()
    repo = Path(__file__).resolve().parents[1]
    cli = repo / 'target/debug/persistence.exe'
    package = args.package.resolve()
    source = json.loads((package / 'report.json').read_text(encoding='utf8'))
    before_user = sha(args.user_data) if args.user_data else None
    result = {'database':str(args.database), 'applied':args.apply, 'user_data_sha256_before':before_user,
              'batches':[]}
    def run(command, manifest):
        output = subprocess.run([str(cli), command, str(args.database), manifest, str(package)],
                                check=True, capture_output=True, text=True, encoding='utf8')
        return json.loads(output.stdout)
    for batch in source['batches']:
        plan = run('plan-package', batch['manifest'])
        if plan['conflicts']:
            raise RuntimeError('Conflicts require review before import: '+str(plan['conflicts']))
        changes = run('apply-package', batch['manifest']) if args.apply else plan
        if changes['conflicts']:
            raise RuntimeError('Catalogue changed during installation: '+str(changes['conflicts']))
        row = {'batch':batch['batch'], 'manifest':batch['manifest'], 'changes':changes}
        if args.apply:
            connection = sqlite3.connect(args.database.as_uri()+'?mode=ro', uri=True)
            row['counts'] = dict(connection.execute('SELECT kind,count(*) FROM catalogue_content GROUP BY kind'))
            connection.close()
            if sum(row['counts'].values()) != batch['cumulative_definitions']:
                # This initial-import driver expects the audited profile. The underlying package
                # API permits extra user entries; their presence needs a different count baseline.
                raise RuntimeError('Unexpected count after batch; stop and inspect the backup/report')
        result['batches'].append(row)
        if args.user_data and sha(args.user_data) != before_user:
            raise RuntimeError('User-data integrity changed; stop before the next batch')
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf8')
        print(json.dumps({'batch':batch['batch'], 'added_definitions':sum(s.startswith('content:') for s in changes['added']),
                          'updated_definitions':sum(s.startswith('content:') for s in changes['updated']),
                          'conflicts':len(changes['conflicts']), 'counts':row.get('counts')},ensure_ascii=False),flush=True)
    if args.apply:
        before = sha(args.database)
        repeated = run('apply-package', 'catalogue.json')
        after = sha(args.database)
        result.update(repeated_full_package=repeated, database_sha256_before_repeat=before,
                      database_sha256_after_repeat=after, user_data_sha256_after=sha(args.user_data) if args.user_data else None)
        args.report.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf8')
        if repeated['added'] or repeated['updated'] or repeated['conflicts'] or before != after:
            raise RuntimeError('Repeat was not a byte-identical no-op')
        print('Verified: repeated full package is a byte-identical no-op; user data unchanged.',flush=True)


if __name__ == '__main__':
    main()
