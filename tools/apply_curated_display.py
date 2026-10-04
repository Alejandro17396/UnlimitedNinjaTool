"""Give hand-curated Equipment/Accessory definitions that lack `display_text` a derived one, in place.

Usage: python tools/apply_curated_display.py INTAKE_DIR DEFINITION.json [DEFINITION.json ...]

The curated example files are the seed's source of truth, so the derivation is written into them (and
the seed and the Intake package then agree). `source_text` is never edited; a bonus that already has a
`display_text` is left alone. The same derivation (`display_text.curated_rows`) is what the package
generator applies to a curated definition that still has none, and the package tests re-derive it.
"""
import collections
import json
import sys
from pathlib import Path

import display_text
from intake_pipeline import Pipeline, read, REPO, source_path


def evidence_for(intake, pipeline):
    confirmations = REPO / 'data/intake/display-label-confirmations.json'
    evidence = display_text.LabelEvidence.from_file(confirmations)
    for area in ('equipment', 'accessories'):
        for row in read(intake / area / 'MASTER-INDEX.json')['sets']:
            d = read(source_path(intake / area, row['manifest']))
            if area == 'equipment':
                bonuses = [b for s in d['stages'] for b in s.get('bonuses', s.get('set_bonuses', []))]
            else:
                snapshots = [s for s in d['snapshots']
                             if not (d['entry_id'].endswith(':susano') and s['snapshot_id'] == 'SEPTEMBER_UNLABELLED')]
                bonuses = [b for s in snapshots for b in s['pair_bonuses'] + ([s['full_set_bonus']] if s.get('full_set_bonus') else [])]
            for b in bonuses:
                if area == 'accessories':
                    b = pipeline.decided(b, pipeline.accessory_id(d), False)
                evidence.add_bonus(display_text.manifest_rows(b, pipeline.stat_ids))
    return evidence


def main(intake, *files):
    pipeline = Pipeline.__new__(Pipeline)
    pipeline.stats = read(REPO / 'data/reference/stats.json')
    pipeline.aliases = Pipeline.build_aliases(pipeline.stats)
    pipeline.effect_occurrences = collections.Counter()
    pipeline.identities = read(REPO / 'data/intake/identity-map.json')
    pipeline.decisions = None
    pipeline.decision_hits = collections.Counter()
    evidence = evidence_for(Path(intake), pipeline)
    registry = display_text.Registry(pipeline.stats['stats'], pipeline.stats.get('display_groups', []))
    for name in files:
        path = Path(name)
        raw = path.read_bytes().decode('utf-8')
        newline = '\r\n' if '\r\n' in raw else '\n'
        text = raw.replace('\r\n', '\n')
        doc = json.loads(text)
        changed = 0

        def derive(bonus):
            nonlocal changed
            if bonus.get('display_text') or not bonus.get('source_text'):
                return bonus
            rows = display_text.curated_rows(bonus['source_text'], bonus['effects'], registry, evidence)
            shown, _ = display_text.normalize_bonus(bonus['source_text'], rows, [], registry, evidence)
            changed += 1
            ordered = {}
            for k, v in bonus.items():
                ordered[k] = v
                if k == 'source_text':
                    ordered['display_text'] = shown
            return ordered
        for holder in [doc, *(doc.get('variants') or [])]:
            for field in ('set_bonuses', 'pair_bonuses'):
                if field in holder:
                    holder[field] = [derive(b) for b in holder[field]]
            if holder.get('full_set_bonus'):
                holder['full_set_bonus'] = derive(holder['full_set_bonus'])
        out = json.dumps(doc, indent=2, ensure_ascii=False) + '\n'
        path.write_bytes(out.replace('\n', newline).encode('utf-8'))
        print(f'{path.name}: {changed} bonuses received a display_text')


if __name__ == '__main__':
    main(*sys.argv[1:])
