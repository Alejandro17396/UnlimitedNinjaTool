"""Reconcile the later user-supplied in-game Warlord evidence into this intake only."""
import json


def reconcile(root, crops):
    evidence_path = root / 'user-evidence/video-manifest.json'
    if not evidence_path.exists():
        return

    def read(path):
        return json.loads((root / path).read_text(encoding='utf-8-sig'))

    def write(path, value):
        (root / path).write_text(json.dumps(value, indent=2, ensure_ascii=False)+'\n', encoding='utf-8')

    def stats(values, flat=False):
        return [dict(stat_id='stat:'+k, value=v, target='SELF',
                     operation='ADD_FLAT' if flat else 'ADD_PERCENT_POINTS') for k,v in values.items()]

    def bonus(text, actions):
        return dict(original_text=text, static_stat_plan=actions, conditional_plan=[])

    video = read('user-evidence/video-manifest.json')
    # Clean item-list icons: no tooltip, cursor, refinement badge or reconstructed pixels.
    boxes = [
        ('Headband','FORCE',1,121,137), ('Necklace','FORCE',1,121,385),
        ('Pendant','CHAKRA',1,121,199), ('Amulet','CHAKRA',17,121,278),
        ('Bangle','AGILITY',1,121,261), ('Bracelet','AGILITY',17,121,340),
        ('Gloves','POWER',1,121,323), ('Ring','POWER',17,121,402)]
    values = dict(FORCE=52000,CHAKRA=52000,AGILITY=54000,POWER=530000)
    tooltips = dict(FORCE=dict(frame=25,second=24,item='Warlord Headband',type='Headwear',pair='Warlord Sniper Set'),
                    CHAKRA=dict(frame=33,second=32,item='Warlord Pendant',type='Jade',pair='Warlord Iron Will Set'),
                    AGILITY=dict(frame=41,second=40,item='Warlord Bangle',type='Bangles',pair='Warlord Upset Set'),
                    POWER=dict(frame=48,second=47,item='Warlord Gloves',type='Glove',pair='Warlord Focus Set'))
    piece_assets = {}
    for name,family,frame,x,y in boxes:
        path=f'accessories/warlord/assets/pieces/BASE/{name}.png'
        piece_assets[name.upper()] = path
        crops.append(dict(source=f'user-evidence/frames/frame-{frame:03d}.png',output=path,
            box=dict(left=x,top=y,width=55,height=55),identity=name.upper(),
            assignment_note=f'BASE Warlord {name}; visible named in-game list row. Native decoded video pixels, no R1/R2 artwork reused.'))

    full_text="""Weaken enemy's ATK+30%
Weaken enemy's DEF+30%
Avoid injury rate+25%
Damage rate+25%
Decrease the success rate of enemy's control skills+30%"""
    pairs = {
        'FORCE':bonus("Force+30000\nAttack+25%\nDecrease the success rate of enemy's control skills+40%",
                      stats(dict(force=30000),True)+stats(dict(attack=25,control_resistance=40))),
        'CHAKRA':bonus('Chakra+30000\nAttack+25%\nDamage rate+25%',
                       stats(dict(chakra=30000),True)+stats(dict(attack=25,damage_rate=25))),
        'AGILITY':bonus('Agility+30000\nAttack+25%\nAvoid injury rate+25%',
                        stats(dict(agility=30000),True)+stats(dict(attack=25,avoid_injury=25))),
        'POWER':bonus('Power+80000\nHP+30%\nIncrease The Success rate of control skills+30%',
                      stats(dict(power=80000),True)+stats(dict(hp=30,control_rate=30)))}
    for family, data in pairs.items():
        data['source_frame'] = f"user-evidence/frames/frame-{tooltips[family]['frame']:03d}.png"
        data['source_pair_name'] = tooltips[family]['pair']
    base_bonuses=dict(pair_bonuses=pairs,full_set_bonus=bonus(full_text,
        stats(dict(weaken_enemy_attack=30,ignore_defense=30,avoid_injury=25,damage_rate=25,control_resistance=30))),
        aggregation_note='One 8-piece bonus repeated on all tooltips; apply once, together with the four active pair bonuses. CC Resistance: Force pair 40 + full set 30 = 70.')
    acc = read('accessories/warlord/manifest.json')
    acc['available_stages'] = ['BASE','R1','R2']
    acc['missing_stages'] = []
    acc['stage_evidence'] = 'BASE from user-supplied in-game redeem list/tooltips and user stage identification; R1/R2 remain the separately labelled historical Discord snapshots.'
    acc['bonuses_by_stage'] = dict(BASE=base_bonuses,**acc['bonuses_by_stage'])
    acc['current_base_evidence'] = 'user-evidence/in-game-reading.json'
    for piece in acc['pieces']:
        family,slot = piece['attribute_family'],piece['slot']
        piece['values_by_stage'] = dict(BASE=values[family],**piece['values_by_stage'])
        piece['assets'] = dict(BASE=piece_assets[slot],**piece['assets'])
        piece['source_piece_name'] = 'Warlord '+slot.title()
        piece['required_level'] = 106
        piece['base_value_authority'] = ('DIRECT_TOOLTIP' if slot in ['HEADBAND','PENDANT','BANGLE','GLOVES']
                                         else 'USER_CONFIRMED_IDENTICAL_PAIR_VALUE')
        piece['base_value_source_frame'] = pairs[family]['source_frame']
    acc['source_images'] += [pairs[f]['source_frame'] for f in tooltips]
    write('accessories/warlord/manifest.json',acc)

    eq = read('equipment/warlord/manifest.json')
    old_header = eq.pop('header_stats')
    eq['available_stages'] = ['BASE','R5']
    eq['missing_stages'] = []
    eq['omitted_stages'] = ['R1','R2','R3','R4']
    eq['omission_reason'] = 'USER_REQUESTED: prepare only BASE and R5; intermediate refinements are intentionally excluded.'
    eq['discord_r5_header'] = dict(stage='R5',stats=old_header,
        authority='DISCORD_SOURCE_WITH_USER_CONFIRMED_STAGE',status='CONFIRMED',
        clarification_id='WE-04',note='User confirms the Discord 71000 / 710000 item-stat header belongs to R5. It is a distinct refinement, not obsolete BASE data.')
    eq['current_base_stats'] = dict(physical_attack=30000,physical_defense=30000,
        strategy_attack=30000,strategy_defense=30000,speed=30000,power=300000)
    eq['header_note'] = 'BASE item stats are 30000 / Belt Power 300000 from user clarification and Belt photo. R5 item stats are 71000 / Belt Power 710000 from the Discord header, with its stage explicitly confirmed by the user. BASE and SSR5 2/4/6 bonuses are both present in the Discord image.'
    eq['header_confirmation'] = 'WE-04'
    eq['current_r5_piece_stats_status'] = 'CONFIRMED'
    eq['current_r5_piece_stats_note'] = 'Use the Discord R5 item-stat header and SSR5 Warlord bonus block; a second in-game R5 photo is not required.'
    for piece in eq['pieces']:
        base_value = 300000 if piece['name']=='Belt' else 30000
        r5_value = 710000 if piece['name']=='Belt' else 71000
        piece['base_stats']=[dict(stat_id=piece['stat_id'],value=base_value)]
        piece['values_by_stage'] = dict(BASE=base_value,R5=r5_value)
        piece['stage_sources'] = dict(BASE='user-evidence/in-game-reading.json',
            R5='equipment/warlord/sources/equipment-base-and-ssr5.png')
        piece['base_stats_stage']='BASE'
        piece['base_stats_authority']='IN_GAME_PHOTO_AND_USER_CONFIRMATION' if piece['name']=='Belt' else 'DIRECT_USER_CONFIRMATION'
    eq['source_images'].append('user-evidence/warlord-belt-base.png')
    eq['current_base_evidence']='user-evidence/in-game-reading.json'
    write('equipment/warlord/manifest.json',eq)
    lines = ['# Warlord equipment: BASE and R5', '',
             'Prepared in English for review; not imported into the application.', '',
             'Only BASE and R5 are included. R1, R2, R3 and R4 are intentionally omitted.', '',
             '| Piece | Individual stat | BASE | R5 |', '|---|---|---:|---:|']
    for piece in eq['pieces']:
        lines.append(f"| {piece['name']} | {piece['stat_id'].removeprefix('stat:').replace('_',' ').title()} | {piece['values_by_stage']['BASE']} | {piece['values_by_stage']['R5']} |")
    lines += ['', '| Required pieces | BASE bonus | R5 bonus |', '|---:|---|---|']
    for count in ['2','4','6']:
        lines.append(f"| {count} | {eq['bonuses_by_stage']['BASE'][count]['original_text']} | {eq['bonuses_by_stage']['R5'][count]['original_text']} |")
    lines += ['', 'BASE item stats come from the supplied Belt photo and direct user confirmation. '
              'R5 item stats come from the Discord header, whose R5 stage is user-confirmed. '
              'Both stage bonus blocks were preserved from that same Discord image.', '']
    (root / 'equipment/warlord/REVIEW.md').write_text('\n'.join(lines),encoding='utf-8')

    reading = dict(authority='USER_SUPPLIED_IN_GAME_CAPTURE',language='en',
        video='user-evidence/warlord-accessories-base.mp4',
        stage='BASE',stage_authority='USER_IDENTIFICATION',
        required_level=106,
        accessory_attributes_per_piece=values,
        pairing_rule='User explicitly confirms the other member of each pair has identical individual stats; the video shows one detailed tooltip per family.',
        tooltip_observations=tooltips,
        artwork_note='All eight BASE icons were independently cropped from visible named in-game rows. Historical R1/R2 icons remain stage-specific and are not reused for BASE.',
        base_bonuses=base_bonuses,
        equipment_photo=dict(path='user-evidence/warlord-belt-base.png',name='Warlord Belt',
            required_level=106,equipment_type='Belts',enchant_level=0,
            enchantment_fortify_attributes=0,power=300000,
            set_name='Warlord Set',set_bonuses_confirmed_match_discord_base=True,
            item_power_not_set_bonus=True),
        source_gaps=[],
        equipment_stage_evidence='BASE: supplied Belt photo and user-confirmed 30000/300000. R5: Discord header 71000/710000 and SSR5 bonuses, with stage assignment explicitly confirmed by the user. Only these two stages are requested.',
        excluded_fields=['Redeem costs','Sale price','Jade slots','Unknown additional attributes','Unrelated UI','Video audio'])
    write('user-evidence/in-game-reading.json',reading)
    clarifications=read('user-clarifications.json')
    for decision in clarifications['decisions']:
        if decision['id']=='WE-01':
            decision['status']='REFINEMENT_ASSIGNMENT_RESOLVED_BY_WE-04'
            decision['resolution_note']='The 71000/710000 values belong to R5; 30000/300000 belongs to BASE. Both stages are retained.'
    clarifications['decisions'] += [
        dict(id='WE-03',resolution='Warlord equipment BASE: 30000 per individual non-Belt piece, 300000 Power for Belt. The supplied unenchanted Belt photo confirms 300000; this does not supersede the separate R5 values.'),
        dict(id='WE-04',resolution='Warlord equipment R5 uses the Discord item-stat header: 71000 for each non-Belt piece and 710000 Power for Belt. BASE uses 30000/300000. The Discord image contains both BASE and SSR5 2/4/6 bonus blocks. Prepare only BASE and R5; intentionally omit R1/R2/R3/R4.',
             correction_to_prior_analysis='The previous classification of 71000/710000 as obsolete BASE evidence, and the claimed R5 evidence gap, were incorrect. Both stage statistics and bonuses are documented.'),
        dict(id='WA-02',resolution='Warlord accessory BASE per-piece attributes: Force 52000, Chakra 52000, Agility 54000, Power 530000. User confirms the unshown tooltip of each partner has the same stats. Use newly extracted BASE artwork for all eight slots; retain separate R1/R2 artwork.')]
    write('user-clarifications.json',clarifications)
    queue=read('review-queue.json')
    queue['resolved_ids'] += ['WE-03','WE-04','WA-02']
    queue['note']='Warlord equipment BASE and R5 item stats and bonuses are documented. Intermediate equipment refinements are intentionally omitted. No application import.'
    queue['source_gaps']=reading['source_gaps']
    write('review-queue.json',queue)
    sources=read('sources.json')
    sources['user_supplied_files']=[dict(video['video'],purpose='CURRENT_WARLORD_BASE_ACCESSORY_EVIDENCE'),
                                   dict(video['equipment_photo'],purpose='CURRENT_WARLORD_BASE_BELT_EVIDENCE')]
    sources['method'] += ' Later reconciled with user-supplied in-game MP4, decoded PNG frames, Belt photo, and direct user clarifications.'
    write('sources.json',sources)
