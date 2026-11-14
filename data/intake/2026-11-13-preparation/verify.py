"""Validate only this review batch, never the live catalogue."""
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parent


def read(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def walk(obj):
    if isinstance(obj, dict):
        yield obj
        for value in obj.values():
            yield from walk(value)
    elif isinstance(obj, list):
        for value in obj:
            yield from walk(value)


docs = {p: read(p) for p in ROOT.rglob('*.json')}
source_doc = read(ROOT / 'sources.json')
sources = source_doc['original_files']
assert len(sources) == 11
for item in sources:
    path = ROOT / item['path']
    assert path.resolve().is_relative_to(ROOT), path
    assert sha(path) == item['sha256'], path
    assert path.stat().st_size == item['bytes'], path

user_sources = source_doc.get('user_supplied_files', [])
for item in user_sources:
    assert sha(ROOT / item['path']) == item['sha256'], item['path']
video_manifest = ROOT / 'user-evidence/video-manifest.json'
video_frames = []
if video_manifest.exists():
    video_frames = read(video_manifest)['frames']
    for frame in video_frames:
        assert sha(ROOT / frame['path']) == frame['sha256'], frame['path']
provenance = read(ROOT / 'CROP-PROVENANCE.json')['assets']
expected_crops = 66 if video_manifest.exists() else 58
assert len(provenance) == expected_crops
assert len({r['output'] for r in provenance}) == expected_crops
for item in provenance:
    assert item['pixel_preservation_verified']
    assert sha(ROOT / item['source']) == item['source_sha256']
    assert sha(ROOT / item['output']) == item['output_sha256']

media = read(ROOT / 'media-verification.json')
assert len(media['gifs']) == 2
for gif in media['gifs']:
    assert gif['frames'] > 1
    assert (ROOT / gif['path']).read_bytes().startswith((b'GIF89a', b'GIF87a'))
    assert sha(ROOT / gif['path']) == gif['sha256']

registry = read(ROOT.parents[1] / 'reference' / 'stats.json')
stat_ids = {s['id'] for s in registry['stats']}
status_ids = {s['id'] for s in registry['statuses']}
entries = [d for p, d in docs.items() if p.name == 'manifest.json']
assert len(entries) == 6
for entry in entries:
    assert entry['application_imported'] is False
    for node in walk(entry):
        if 'stat_id' in node:
            assert node['stat_id'] in stat_ids, node['stat_id']
        for ident in node.get('stat_ids', []):
            assert ident in stat_ids, ident
        if 'status_id' in node:
            assert node['status_id'] in status_ids, node['status_id']
        for value in node.values():
            if isinstance(value, str) and not value.startswith('https:') and '/' in value and value.endswith(('.png', '.gif')):
                assert (ROOT / value).is_file(), value

result = dict(status='PASS', entries=6, discord_originals=11, user_supplied_files=len(user_sources),
              decoded_video_frames=len(video_frames), crops=expected_crops,
              pixel_preservation_verified=True, animated_gifs=media['gifs'],
              json_files=len(docs), stat_references='ALL_REGISTERED',
              pending_clarification_questions=len(read(ROOT / 'review-queue.json')['items']),
              scope='Intake integrity only; user decisions recorded in user-clarifications.json. No application import.')
(ROOT / 'verification-report.json').write_text(json.dumps(result, indent=2) + '\n', encoding='utf-8')
print(json.dumps(result, indent=2))
