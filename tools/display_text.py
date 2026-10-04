"""Evidence-backed `display_text` for Equipment and Accessory bonuses.

`source_text` is the literal source and never changes. `display_text` is that same text with the
stat *labels* the manifest evidence supports replaced by the canonical `display_name` of the stat
registry (the name Static Summary also prints). Nothing is synthesised from effects: numbers, signs,
punctuation, line layout and every clause that is not a normalised static stat stay byte for byte.

Only labels are replaced, and only when
  * the manifest row resolves the label to the stat ids the engine already uses,
  * the row carries no structured qualifier (target, scope, trigger, ...),
  * the evidence suffices: a confirmed row status, or (rows without a confirming status) the same
    label confirmed elsewhere for exactly the same stat ids, or an explicit registry alias, with no
    contradictory evidence for that label, or a purely typographic variant of the canonical name,
  * the clause is located exactly once in the source text.
Anything else stays literal and is recorded as `pending` in the report.
"""
import collections
import re

# A confirmation made by the Intake itself, per clause.
CONFIRMED_STATUSES = frozenset({
    'USER_CONFIRMED', 'USER_CONFIRMED_U09', 'CONFIRMED_VOCABULARY_OR_EXPLICIT_SOURCE',
    'SOURCE_CONTEXT_WITH_CONFIRMED_STAT_IDENTITY', 'SEMANTICS_CONFIRMED_MAPPING_ABSENT',
    'USER_DECISION_2026_10_04'})
# Terminology the application already uses (Final DMG, Phy/Str. DEF); approved as display convention.
CONVENTION_STATUSES = frozenset({'EXISTING_LOCAL_TERMINOLOGY', 'EXISTING_STRUCTURAL_DEFENSE_PAIR'})
OWN_STATUSES = CONFIRMED_STATUSES | CONVENTION_STATUSES
# Statuses that say nothing about how sure the mapping is (the label is merely retained).
UNCONFIRMED_STATUSES = frozenset({None, 'SOURCE_LABEL_RETAINED'})

# Row fields that carry no semantic qualifier. Any other field forces the label to stay literal.
BENIGN_STATIC_FIELDS = frozenset({
    'stat_id', 'raw_term', 'value', 'unit', 'target', 'origin', 'identity_interpretation_source',
    'normalization_status', 'normalization_provenance', 'resolved_review_ids', 'normalization_group',
    'canonical_stat_name', 'source_format_note'})
BENIGN_NORMALIZED_FIELDS = frozenset({
    'source_clause_raw', 'source_label_raw', 'value', 'source_unit', 'stat', 'unit',
    'normalization_status', 'normalization_evidence', 'source_id', 'stat_application',
    'additional_trigger', 'stat_id', 'source_value_raw', 'resolved_review_id', 'resolved_review_ids',
    'review_queue_ids', 'review_residual_id', 'normalized_stat'})

# Fields that are benign only with this value: an explicit negation (`false`) documents that the wording
# adds nothing beyond the structured stat (Baryon `Bonus damage after attack`, review BQ07 RESOLVED).
BENIGN_NORMALIZED_WHEN = {'wording_after_attack_introduces_trigger': False}
# A trailing parenthetical the manifest documents with a field of its own. The substitution replaces only
# the label, so the parenthetical stays in the display verbatim and the nuance is not lost.
PRESERVED_PARENTHETICALS = {
    ('cap_policy', 'CAN_BREAK_LIMIT_EXPLICIT_SOURCE'): r'\(\s*can\s+break\s+limit\s*\)'}

NUMBER = r'\d[\d,]*(?:\.\d+)?'
LEFT = r'(?<![A-Za-z0-9])'


def key(label):
    return re.sub(r'[^a-z0-9]', '', label.lower())


def flex(text):
    """Regex for `text` that tolerates any whitespace (line wraps) and either apostrophe."""
    parts = []
    for ch in text.strip():
        if ch in "'’‘":
            parts.append("['’‘]")
        elif ch.isspace():
            parts.append(r'\s+')
        else:
            parts.append(re.escape(ch))
    return re.sub(r'(?:\\s\+)+', lambda _: r'\s+', ''.join(parts))


def numbers(text):
    return [float(n.replace(',', '')) for n in re.findall(NUMBER, text)]


def row_stat_label(row):
    """The label the engine resolves a manifest row by (shared with `Pipeline.modifiers`)."""
    label = row.get('stat_id') or row.get('stat') or row.get('normalized_stat')
    if not label and row.get('normalization_status') not in ('REVIEW', 'REVIEW_OR_RAW_ONLY'):
        label = row.get('canonical_stat_name', row.get('canonical_concept'))
    return label


class Row:
    __slots__ = ('family', 'label', 'clause', 'value', 'ids', 'status', 'authority', 'context', 'group',
                 'stat_label')

    def __init__(self, family, label, clause, value, ids, status, authority, context, group=None,
                 stat_label=None):
        self.family, self.label, self.clause, self.value = family, label, clause, value
        self.ids, self.status, self.authority, self.context, self.group = ids, status, authority, context, group
        self.stat_label = stat_label  # what the manifest names as the stat (an id or a stat name)


def manifest_rows(bonus, resolve):
    """Neutral rows from either manifest schema, with the same row selection as the conversion.

    Equipment manifests carry `static_stats` (`raw_term` + explicit `stat_id`); Accessory manifests
    carry `normalized_stats` (`source_clause_raw`, `source_label_raw`, `stat`, status, evidence).
    `resolve(label)` returns the stat ids the engine uses for that manifest stat label.
    """
    rows = []
    if 'static_stats' in bonus:
        for r in bonus['static_stats']:
            context = ['field:' + k for k in r if k not in BENIGN_STATIC_FIELDS]
            if r.get('target') not in (None, 'WEARER'):
                context.append('target:' + str(r.get('target')))
            rows.append(Row('static_stats', r.get('raw_term'), None, r.get('value'),
                            resolve(row_stat_label(r)), r.get('normalization_status'),
                            r.get('identity_interpretation_source'), context,
                            r.get('normalization_group'), row_stat_label(r)))
        return rows
    for r in bonus.get('normalized_stats', []):
        clause = r['source_clause_raw']
        label = r.get('source_label_raw')
        # The documented parenthetical is set aside to find the label and stays in the text untouched.
        kept = [k for k, pattern in PRESERVED_PARENTHETICALS.items()
                if r.get(k[0]) == k[1] and re.search(r'\s*' + pattern + r'\s*$', clause, re.I)]
        bare = re.sub(r'\s*' + PRESERVED_PARENTHETICALS[kept[0]] + r'\s*$', '', clause, flags=re.I) if kept else clause
        if not label:
            tail = re.search(r'\s*(?:by\s+)?[+\-−]?\s*' + NUMBER + r'\s*%?\s*[,.]?\s*$', bare)
            label = bare[:tail.start()].strip() if tail else None
            if label is not None and re.search(r'\d', label):
                label = None
        benign = BENIGN_NORMALIZED_FIELDS | {k for k, v in BENIGN_NORMALIZED_WHEN.items() if r.get(k) is v}
        benign |= {k[0] for k in kept}
        context = ['field:' + k for k in r if k not in benign]
        if r.get('additional_trigger') not in (None, 'NONE'):
            context.append('additional_trigger:' + str(r['additional_trigger']))
        if r.get('stat_application') not in (None, 'STATIC_BONUS_WHEN_REQUIREMENT_MET'):
            context.append('stat_application:' + str(r['stat_application']))
        if label:
            hit = re.search(flex(label), bare, re.I)
            rest = bare[:hit.start()] + bare[hit.end():] if hit else bare
            rest = re.sub(r'\s*(?:by\s+)?[+\-−:]?\s*' + NUMBER + r'\s*%?', '', rest, count=1)
            if rest.strip(' ,.;\n'):
                context.append('clause_has_extra_text')
        evidence = r.get('normalization_evidence')
        authority = evidence.get('authority') if isinstance(evidence, dict) else evidence
        rows.append(Row('normalized_stats', label, clause, r.get('value'), resolve(row_stat_label(r)),
                        r.get('normalization_status'), authority, context, None, row_stat_label(r)))
    return rows


class Group:
    """One source clause: a single row, or several rows the manifest resolves from the same label."""
    __slots__ = ('rows', 'label', 'clause', 'value', 'ids', 'span', 'status')

    def __init__(self, row):
        self.rows = [row]
        self.label, self.clause, self.value = row.label, row.clause, row.value
        self.ids = list(row.ids)
        self.span = None

    def add(self, row):
        self.rows.append(row)
        self.ids.extend(row.ids)

    def source_key(self):
        if self.rows[0].family == 'normalized_stats':
            return ('clause', re.sub(r'\s+', ' ', self.clause).strip().lower())
        return ('label', key(self.label or ''), self.value)


def build_groups(rows):
    """Rows resolved from the same source clause form one group when they name different stats."""
    groups = []
    open_groups = {}
    for row in rows:
        probe = Group(row)
        k = probe.source_key()
        group = open_groups.get(k)
        if group is not None and not (set(row.ids) & set(group.ids)):
            group.add(row)
            continue
        groups.append(probe)
        open_groups[k] = probe
    return groups


class Registry:
    def __init__(self, stats, groups=()):
        self.names = {s['id']: s['display_name'] for s in stats}
        self.groups = {g['id']: g for g in groups}
        self.alias = collections.defaultdict(set)
        self.canonical = set()
        for s in stats:
            self.canonical.update({s['id'], key(s['display_name'])})
            for label in [s['display_name'], *s.get('aliases', [])]:
                self.alias[key(label)].add(s['id'])

    def names_the_stat(self, label):
        """True when the manifest names the stat itself (an id or a display name), not a source label."""
        return bool(label) and (label in self.canonical or key(label) in self.canonical)


# Showing one source label that means several stats as several clauses is paused: the generic
# Attack/Defense question (see docs/29) decides how that must read.
MULTI_STAT_DISPLAY = False


class LabelEvidence:
    """What the manifests, taken together, say about a label (never about a lookalike).

    `confirmations` are explicit human decisions kept in the repository
    (data/intake/display-label-confirmations.json): {label, stat_ids, source}.
    """

    def __init__(self, confirmations=(), group_labels=()):
        self.confirmed = collections.defaultdict(collections.Counter)
        self.mapped = collections.defaultdict(collections.Counter)
        self.confirmations = {key(c['label']): (frozenset(c['stat_ids']), c['source']) for c in confirmations}
        # Source wordings that mean the whole display group (generic `Defense`), never an arbitrary pair.
        self.group_labels = {key(label): (g['group'], g['source']) for g in group_labels for label in g['labels']}

    @classmethod
    def from_file(cls, path):
        """Evidence seeded with the explicit decisions of display-label-confirmations.json."""
        import json
        import pathlib
        path = pathlib.Path(path)
        if not path.exists():
            return cls()
        data = json.loads(path.read_text(encoding='utf-8-sig'))
        return cls(data.get('confirmations', []), data.get('display_groups', []))

    def confirmation(self, label_key):
        return self.confirmations.get(label_key)

    def group_label(self, label_key):
        return self.group_labels.get(label_key)

    def add_bonus(self, rows):
        for group in build_groups(rows):
            if not group.label or any(not r.ids for r in group.rows):
                continue
            ids = frozenset(group.ids)
            self.mapped[key(group.label)][ids] += 1
            if all(r.status in OWN_STATUSES for r in group.rows):
                self.confirmed[key(group.label)][ids] += 1


def _display_group(group, registry, evidence):
    """The registry display group a conjoint wording (generic Defense) stands for, when the clause's stats
    are exactly the group's; None otherwise. Never applies to an arbitrary pair of stats."""
    decided = evidence.group_label(key(group.label))
    if decided is None or decided[0] not in registry.groups:
        return None
    g = registry.groups[decided[0]]
    if len(group.ids) == len(g['stat_ids']) and set(group.ids) == set(g['stat_ids']):
        return g, decided[1]
    return None


def _judge(group, registry, evidence):
    verdict, detail = _judge_evidence(group, registry, evidence)
    if verdict == 'replace' and len(group.rows) > 1 and detail['tier'] != 'display_group' and not MULTI_STAT_DISPLAY:
        return 'pending', ('MULTI_STAT_DISPLAY_PENDING',
                           'the evidence supports the stats, but how one label for several stats reads is undecided')
    return verdict, detail


def _judge_evidence(group, registry, evidence):
    """('keep'|'replace'|'pending', detail). `replace` detail carries the evidence tier."""
    rows = group.rows
    if any(not r.ids for r in rows):
        return 'pending', ('REVIEW_NO_STRUCTURED_MAPPING', 'the manifest has no stat for this clause (status %s)' % rows[0].status)
    if not group.label:
        return 'pending', ('NO_CLEAN_LABEL', 'the clause has no separable label')
    names = [registry.names[i] for i in group.ids]
    if len(rows) == 1 and len(names) == 1 and group.label.strip() == names[0]:
        return 'keep', None
    context = sorted({c for r in rows for c in r.context})
    if context:
        return 'pending', ('QUALIFIER_CONTEXT', ', '.join(context))
    shared = _display_group(group, registry, evidence) if len(names) > 1 else None
    if shared is not None:
        if group.label.strip() == shared[0]['display_name']:
            return 'keep', None
        return 'replace', {'tier': 'display_group', 'status': rows[0].status, 'authority': shared[1],
                           'group': shared[0]}
    if len(rows) == 1 and len(names) > 1:
        return 'pending', ('MULTI_STAT_NOT_EXPLICIT', 'only the conversion alias table expands this label to several stats')
    ids = frozenset(group.ids)
    k = key(group.label)
    if len(rows) == 1 and len(names) == 1 and k == key(names[0]):
        return 'replace', {'tier': 'typographic', 'status': rows[0].status, 'authority': rows[0].authority}
    other = [i for i in evidence.mapped.get(k, {}) if i != ids]
    decided = evidence.confirmation(k)
    if decided is not None and decided[0] != ids:
        other.append(decided[0])
    registry_ids = registry.alias.get(k)
    if other or (registry_ids is not None and frozenset(registry_ids) != ids and len(rows) == 1):
        return 'pending', ('LABEL_CONTRADICTED', 'the label is also resolved to %s' % sorted(map(sorted, other)) if other
                           else 'the registry resolves the label to %s' % sorted(registry_ids))
    if all(r.status in OWN_STATUSES for r in rows):
        return 'replace', {'tier': 'row_status', 'status': rows[0].status, 'authority': rows[0].authority}
    if len(rows) > 1 and all(r.group for r in rows):
        return 'replace', {'tier': 'explicit_group', 'status': rows[0].status, 'authority': rows[0].group}
    if len(rows) > 1 and all(r.status in UNCONFIRMED_STATUSES and registry.names_the_stat(r.stat_label)
                             for r in rows):
        # The manifest itself resolves one source label to several named stats, one row each.
        return 'replace', {'tier': 'explicit_rows', 'status': rows[0].status,
                           'authority': 'one manifest row per stat for the same source label'}
    if all(r.status in UNCONFIRMED_STATUSES for r in rows):
        confirmed = evidence.confirmed.get(k, {}).get(ids, 0)
        if confirmed:
            return 'replace', {'tier': 'corroborated', 'status': rows[0].status,
                               'authority': 'same label confirmed in %d other clause(s) for the same stat ids' % confirmed}
        if len(rows) == 1 and registry_ids is not None and frozenset(registry_ids) == ids:
            return 'replace', {'tier': 'registry_alias', 'status': rows[0].status, 'authority': 'stat registry alias'}
        if decided is not None and decided[0] == ids:
            return 'replace', {'tier': 'user_confirmation', 'status': rows[0].status, 'authority': decided[1]}
        return 'pending', ('LABEL_UNCORROBORATED', 'no confirmed clause and no registry alias supports this label')
    if any(r.status == 'LOCAL_CONTEXTUAL_TYPO' for r in rows):
        if all(r.status == 'LOCAL_CONTEXTUAL_TYPO' for r in rows) and decided is not None and decided[0] == ids:
            # The Intake keeps the source typo and refuses a global alias; the display reads the stat the
            # row already maps to, only for a typo a human decision names explicitly.
            return 'replace', {'tier': 'user_confirmation', 'status': rows[0].status, 'authority': decided[1]}
        return 'pending', ('TYPO_OR_CONTEXTUAL_LABEL', 'the Intake marks this label as a contextual typo')
    return 'pending', ('UNRECOGNISED_STATUS', str(rows[0].status))


def _candidates(group, text):
    if group.rows[0].family == 'normalized_stats':
        pattern = LEFT + flex(group.clause) + r'(?!\d)'
        return [m.span() for m in re.finditer(pattern, text, re.I)]
    pattern = LEFT + flex(group.label) + r'\s*[:+\-−]?\s*(' + NUMBER + r')\s*%?'
    spans = []
    for m in re.finditer(pattern, text, re.I):
        if group.value is not None and float(m.group(1).replace(',', '')) == float(group.value):
            spans.append(m.span())
    return spans


def _locate(groups, text):
    """Assign every group its own span, longest clause first; returns {id(group): reason} for failures."""
    taken, failures = [], {}
    pending = sorted(groups, key=lambda g: -len(g.clause or g.label or ''))
    by_pattern = collections.defaultdict(list)
    for g in pending:
        by_pattern[g.source_key()].append(g)
    for g in pending:
        if g.label is None and g.clause is None:
            continue
        free =[s for s in _candidates(g, text) if not any(s[0] < e and b < s[1] for b, e in taken)]
        twins = by_pattern[g.source_key()]
        index = twins.index(g)
        if not free:
            failures[id(g)] = ('CLAUSE_NOT_LOCATED', 'the clause is not found in the source text')
        elif len(free) > len(twins) - index:
            failures[id(g)] = ('AMBIGUOUS_MATCH', 'the clause matches %d places' % len(free))
        else:
            g.span = free[0]
            taken.append(g.span)
    return failures


def _unwrap_spans(text, mechanic_texts, blocked):
    """Layout wraps inside a clause the manifest itself identifies as one clause."""
    result = []
    for clause in mechanic_texts:
        if len(clause) < 12 or not re.search(r'\s', clause):
            continue
        hits = [m.span() for m in re.finditer(flex(clause), text, re.I)]
        if len(hits) != 1:
            continue
        begin, end = hits[0]
        if '\n' not in text[begin:end] or any(begin < e and b < end for b, e in blocked):
            continue
        breaks = list(BREAK.finditer(text[begin:end]))
        if not all(is_wrap(text[begin:begin + m.start()], text[begin + m.end():end]) for m in breaks):
            continue
        result.append((begin, end, clause))
    return result


BREAK = re.compile(r'[^\S\n]*\n[^\S\n]*')
TRIGGER_START = re.compile(r'(?:After|Before|When|If|Deals?)\b')


def is_wrap(before, after):
    """A line break that cannot separate two clauses: the line before does not end a sentence, the line
    after does not open a parenthesis or a new trigger."""
    before, after = before.rstrip(), after.lstrip()
    if not before or not after or after.startswith('(') or TRIGGER_START.match(after):
        return False
    if before.endswith(('.', ';', ':', '!', '?')):
        return False
    return not before.endswith(')') or after[0].islower()


def _single_mechanic_wraps(text, groups, mechanic_count, blocked):
    """Without a manifest clause text: when the manifest records exactly one non-static mechanic and the
    text outside the stat clauses is one block, that block is one clause and its wraps are layout."""
    if mechanic_count != 1:
        return []
    covered = [False] * len(text)
    for g in groups:
        if g.span:
            for i in range(*g.span):
                covered[i] = True
    blocks = [m for m in re.finditer(r'[^\0]+', ''.join('\0' if f else c for c, f in zip(text, covered)))
              if m.group().strip(' ,;\n')]
    if len(blocks) != 1:
        return []
    raw = blocks[0]
    lead = len(raw.group()) - len(raw.group().lstrip(' ,;\n'))
    begin = raw.start() + lead
    end = raw.start() + len(raw.group().rstrip(' ,;\n'))
    if any(begin < e and b < end for b, e in blocked):
        return []
    breaks = list(BREAK.finditer(text[begin:end]))
    ok = [m for m in breaks if is_wrap(text[begin:begin + m.start()], text[begin + m.end():end])]
    return [(begin, end, len(ok), len(breaks))] if ok else []


def _join_wraps(segment):
    """Join every break of `segment` that is a layout wrap; keep the others."""
    pieces, last = [], 0
    for m in BREAK.finditer(segment):
        if is_wrap(segment[:m.start()], segment[m.end():]):
            pieces.append(segment[last:m.start()])
            pieces.append(' ')
            last = m.end()
    pieces.append(segment[last:])
    return ''.join(pieces)


def normalize_bonus(source, rows, mechanic_texts, registry, evidence, mechanic_count=None, clause_decisions=()):
    """Return (display_text, report entry). Raises if an invariant of the substitution is broken.

    `clause_decisions` are explicit human decisions (data/intake/display-clause-decisions.json) for a label inside a
    clause the policy keeps literal because it is not a static stat (a triggered effect): the label is replaced by the
    registered name of the stats the decision names, once, and nothing else in the clause changes.
    """
    groups = build_groups(rows)
    failures = _locate(groups, source)
    replacements, pending = [], []
    for group in groups:
        verdict, detail = _judge(group, registry, evidence)
        names = [registry.names[i] for i in group.ids]
        if verdict == 'replace' and id(group) in failures:
            verdict, detail = 'pending', failures[id(group)]
        if verdict == 'pending':
            pending.append({'label': group.label, 'clause': group.clause, 'stat_ids': group.ids,
                            'status': group.rows[0].status, 'code': detail[0], 'detail': detail[1]})
            continue
        if verdict == 'keep' or group.span is None:
            continue
        begin, end = group.span
        span_text = source[begin:end]
        hit = re.search(flex(group.label), span_text, re.I)
        if hit is None:
            pending.append({'label': group.label, 'clause': group.clause, 'stat_ids': group.ids,
                            'status': group.rows[0].status, 'code': 'LABEL_NOT_IN_CLAUSE',
                            'detail': 'the label is not inside its clause'})
            continue
        rest = span_text[hit.end():]
        if detail['tier'] == 'display_group':
            lo, hi = begin + hit.start(), begin + hit.end()
            names = [detail['group']['display_name']]
            replacement = names[0]
            kind = 'display_group'
        elif len(names) == 1:
            lo, hi = begin + hit.start(), begin + hit.end()
            replacement = names[0]
            kind = 'typographic' if detail['tier'] == 'typographic' else 'label'
        else:
            lo, hi = begin + hit.start(), end
            replacement = ', '.join(n + rest for n in names)
            kind = 'multi_stat'
        original = source[lo:hi]
        if kind == 'display_group':
            assert numbers(replacement) == numbers(original) == [], (source, replacement)
        elif kind == 'multi_stat':
            assert numbers(replacement) == numbers(original) * len(names), (source, replacement)
        else:
            assert numbers(replacement) == numbers(original) == [], (source, replacement)
        replacements.append({
            'from': original, 'to': replacement, 'span': [lo, hi], 'kind': kind, 'stat_ids': group.ids,
            'canonical_names': names, 'clause': source[begin:end], 'tier': detail['tier'],
            'status': detail['status'], 'authority': detail['authority']})
    blocked = [tuple(r['span']) for r in replacements] + [g.span for g in groups if g.span]
    unwrapped = []
    for begin, end, clause in _unwrap_spans(source, mechanic_texts, blocked):
        unwrapped.append({'span': [begin, end], 'clause': clause, 'tier': 'manifest_clause'})
    for begin, end, joined, breaks in _single_mechanic_wraps(
            source, groups, mechanic_count, blocked + [tuple(u['span']) for u in unwrapped]):
        unwrapped.append({'span': [begin, end], 'clause': source[begin:end], 'tier': 'single_manifest_mechanic',
                          'breaks_joined': joined, 'breaks_kept': breaks - joined})
    edits = sorted(
        [(r['span'][0], r['span'][1], r['to']) for r in replacements] +
        [(b, e, _join_wraps(source[b:e])) for b, e in [tuple(u['span']) for u in unwrapped]], reverse=True)
    display = source
    for lo, hi, new in edits:
        display = display[:lo] + new + display[hi:]
    for decision in clause_decisions:
        if display.count(decision['from']) != 1:
            raise ValueError('Clause decision does not match exactly once: %r in %r' % (decision['from'], display))
        assert numbers(decision['from']) == numbers(decision['to']) == [], decision
        begin = display.index(decision['from'])
        line = display[display.rfind('\n', 0, begin) + 1:]
        line = line.split('\n', 1)[0]
        display = display[:begin] + decision['to'] + display[begin + len(decision['from']):]
        replacements.append({
            'from': decision['from'], 'to': decision['to'], 'span': None, 'kind': 'decided_clause',
            'stat_ids': decision['stat_ids'], 'canonical_names': [registry.names[i] for i in decision['stat_ids']],
            'clause': line, 'tier': 'user_decision', 'status': None, 'authority': decision['source']})
    covered = [False] * len(source)
    for g in groups:
        if g.span:
            for i in range(*g.span):
                covered[i] = True
    uncovered = ''.join('\0' if f else c for c, f in zip(source, covered))
    preserved = [p.strip(' ,;\n') for p in re.split(r'\0+', uncovered) if p.strip(' ,;\n')]
    changed = bool(replacements or unwrapped)
    entry = {
        'source_text': source, 'display_text': display,
        'outcome': ('partial' if changed and pending else 'normalized' if changed else
                    'literal_pending' if pending else 'unchanged'),
        'replacements': replacements, 'unwrapped_lines': unwrapped, 'preserved_text': preserved,
        'pending': pending,
        # Informational radar: a break followed by a lowercase letter is probably a layout wrap that no
        # manifest clause identifies, so it is left as the source has it.
        'probable_wraps_left': len(re.findall(r'\n[a-z]', display))}
    return display, entry


CLAUSE = re.compile(r'(?:^|(?<=\n)|(?<=, )|(?<=\. ))([A-Za-z][^\n,]*?)\s*[:+\-−]?\s*(' + NUMBER + r')\s*%?(?!\d)', re.M)


def curated_rows(source, effects, registry, evidence):
    """Rows for a hand-curated bonus, which has no manifest row of its own: the bonus's own structured
    ALWAYS contributions name the stats, and a clause counts only when its label is the canonical name,
    a typographic variant of it, or a label confirmed elsewhere for exactly that stat."""
    def label_ok(label, stat_id):
        k = key(label)
        ids = frozenset([stat_id])
        return (k == key(registry.names[stat_id]) or evidence.confirmed.get(k, {}).get(ids, 0) > 0
                or registry.alias.get(k) == {stat_id}
                or (evidence.confirmation(k) or (None,))[0] == ids)
    candidates = list(CLAUSE.finditer(source))
    used, rows = set(), []
    for effect in effects:
        if effect['trigger'] != 'ALWAYS':
            continue
        for action in effect['actions']:
            if action['type'] != 'MODIFY_STAT' or action['stat_id'] not in registry.names:
                continue
            sid, value = action['stat_id'], float(action['value'])
            hits = [m for m in candidates if m.span() not in used
                    and float(m.group(2).replace(',', '')) == value and label_ok(m.group(1).strip(), sid)]
            if len(hits) == 1:
                used.add(hits[0].span())
                rows.append(Row('normalized_stats', hits[0].group(1).strip(), hits[0].group(0), value, [sid],
                                None, 'hand-curated bonus: the clause carries a stat of its own effects',
                                [], None, sid))
    return rows


CLAUSE_KEYS = ('raw_text', 'raw_source_clause', 'source_clause_raw', 'raw_clause')


def mechanic_clauses(bonus):
    """Source clauses the manifest attaches to its non-static mechanics (used only to join layout wraps)."""
    found = []

    def walk(value):
        if isinstance(value, dict):
            for k, v in value.items():
                if k in CLAUSE_KEYS and isinstance(v, str):
                    found.append(v)
                else:
                    walk(v)
        elif isinstance(value, list):
            for v in value:
                walk(v)
    for field in ('mechanics', 'effects', 'other_effects_mechanics'):
        walk(bonus.get(field) or [])
    return found


POLICY = (
    'display_text = source_text with the stat labels supported by manifest evidence replaced by the '
    'stat registry display_name. source_text is never edited. Numbers, signs, punctuation, line layout '
    'and clauses that are not confirmed static stats stay literal. Layout wraps are joined only inside a '
    'clause the manifest itself identifies as one clause. Nothing is synthesised from effects.')


def report(entries, untouched):
    """Audit report: one entry per generated bonus plus aggregate counters by area and in total."""
    def counters(items):
        outcomes = collections.Counter(e['outcome'] for e in items)
        kinds = collections.Counter(r['kind'] for e in items for r in e['replacements'])
        tiers = collections.Counter(r['tier'] for e in items for r in e['replacements'])
        stats = collections.Counter(n for e in items for r in e['replacements'] for n in r['canonical_names'])
        pending = collections.Counter(p['code'] for e in items for p in e['pending'])
        return {
            'bonuses': len(items),
            'bonuses_modified': sum(1 for e in items if e['display_text'] != e['source_text']),
            'outcomes': dict(sorted(outcomes.items())),
            'clauses_normalized': sum(len(e['replacements']) for e in items),
            'clauses_by_kind': dict(sorted(kinds.items())),
            'clauses_by_evidence_tier': dict(sorted(tiers.items())),
            'clauses_by_canonical_stat': dict(sorted(stats.items())),
            'layout_wraps_joined': sum(len(e['unwrapped_lines']) for e in items),
            'probable_wraps_left': sum(e['probable_wraps_left'] for e in items),
            'pending_clauses': sum(len(e['pending']) for e in items),
            'pending_by_code': dict(sorted(pending.items())),
        }
    intake = [e for e in entries if e['origin'] == 'intake']
    curated = [e for e in entries if e['origin'] == 'curated']
    areas = sorted({e['area'] for e in intake})
    return {
        'policy': POLICY,
        'summary': {'total': counters(entries),
                    **{a: counters([e for e in intake if e['area'] == a]) for a in areas},
                    'curated': counters(curated)},
        'definitions_curated_normalized': sorted({e['definition'] for e in curated}),
        'definitions_untouched': untouched,
        'bonuses': entries,
    }


REASONS = {
    'REVIEW_NO_STRUCTURED_MAPPING': 'The Intake leaves the clause in REVIEW (no stat is mapped); it has no MODIFY_STAT effect and stays literal until a person resolves it.',
    'QUALIFIER_CONTEXT': 'The manifest row carries structured qualifiers (scope, beneficiary, immunity or component fields); the wording is kept until each case is reviewed individually.',
    'LABEL_UNCORROBORATED': 'No row without its own status is confirmed elsewhere for this exact label and stat ids, and the label is not a registry alias; kept literal.',
    'LABEL_CONTRADICTED': 'The same label is resolved to different stats elsewhere; kept literal.',
    'MULTI_STAT_DISPLAY_PENDING': 'The evidence supports the several stats, but how one source label for several stats should read (for example generic Defense) awaits a decision.',
    'MULTI_STAT_NOT_EXPLICIT':'Only the conversion alias table, not the manifest, expands this label to several stats; kept literal.',
    'NO_CLEAN_LABEL': 'The clause has trailing text after the value, so its label cannot be separated safely; kept literal.',
    'TYPO_OR_CONTEXTUAL_LABEL': 'The Intake marks the label as a contextual typo of the source; kept literal.',
    'CLAUSE_NOT_LOCATED': 'The clause was not found in the source text; kept literal.',
    'AMBIGUOUS_MATCH': 'The clause matches several places of the source text; kept literal.',
    'LABEL_NOT_IN_CLAUSE': 'The label is not inside its clause; kept literal.',
    'UNRECOGNISED_STATUS': 'The row status is not one the policy knows; kept literal.',
}


def exceptions(report_data):
    """The reviewed list of clauses allowed to keep a non-canonical label (the audit snapshot)."""
    result = []
    for e in report_data['bonuses']:
        for p in e['pending']:
            result.append({
                'definition': e['definition'], 'stage': e['stage'], 'scope': e['scope'],
                'label': p['label'], 'clause': p['clause'], 'stat_ids': p['stat_ids'],
                'code': p['code'], 'reason': REASONS[p['code']]})
    return sorted(result, key=lambda r: (r['definition'], r['stage'], r['scope'], str(r['clause'] or r['label'])))


if __name__ == '__main__':
    import json
    import sys
    if len(sys.argv) == 3 and sys.argv[1] == 'exceptions':
        data = json.loads(open(sys.argv[2], encoding='utf-8').read())
        print(json.dumps({'note': 'Reviewed snapshot of clauses that keep their source wording. Regenerate with '
                                  '`python tools/display_text.py exceptions <package>/display-normalization.json`; '
                                  'every change must be reviewed.',
                          'exceptions': exceptions(data)}, ensure_ascii=False, indent=2))
    else:
        sys.exit('usage: python tools/display_text.py exceptions REPORT.json')
