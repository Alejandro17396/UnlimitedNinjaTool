"""Read frozen Rust/Python evidence; write a compact, traceable test oracle only."""
import hashlib
import importlib.util
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def read(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def compact(node):
    if isinstance(node, list):
        return [compact(v) for v in node]
    if isinstance(node, dict):
        if "provenance" in node and "signal" in node and "availability" in node:
            return dict(unit=dict(ability=node["unit"]["ability"]), availability=node["availability"],
                        provenance={k:v for k,v in node["provenance"].items() if k in ("effect_id","action_index")},
                        signal={k:v for k,v in node["signal"].items() if k in ("stat_id","operation")},value=node.get("value"))
        # These unused provenance/catalogue properties stay in the frozen source.
        return {k: compact(v) for k, v in node.items() if k not in {
            "mechanics", "counters", "protections", "opening_comparison", "source_text",
            "evidence", "contributions", "paired_opening_modifiers", "documented_mechanics_json",
        }}
    return node


def expected(row):
    return dict(id=row["witness"]["id"], score=row["score"], band=row["classification"]["band"],
                components=row["components"], contributions=row["contributions"],
                percentile=row["classification"]["percentile"])


def boost_feature(row):
    w=row["witness"]
    return dict(id=w["id"],name=w["name"],source_nature="NONE",role="",scope_shares=[0,0,0],extra_scope_shares=[0,0,0],evidence={},
                values={k:float(w[source]) for k,source in [("magnitude","magnitude"),("eligible_fraction","eligible_fraction"),("predicate_breadth","predicate_breadth"),("selection_extent","selection_extent"),("target_exists","target_exists"),("availability","temporal_initial")]})


def main():
    paths = dict(diagnostic="target/mechanical-cc-calibration-validated-20261009/mechanical-cc-diagnostic.json",
                 application="target/cc-focal-v6-final-20261009/focal.json",
                 boost="target/cc-boost-unified-v8-validated-final-20261009/unified-boost.json")
    data, app, boost = (read(paths[k]) for k in ("diagnostic", "application", "boost"))
    result = dict(sources={k: dict(path=p, sha256=hashlib.sha256((ROOT/p).read_bytes()).hexdigest()) for k,p in paths.items()}, stages={})
    for stage in ("BASE", "MAX"):
        candidates = [compact(c) for c in data["candidates"] if c["stage"] == stage
                      and any(ctx["application"]["applications"] for ctx in c["contexts"])]
        rows = boost["stages"][stage]["boost"]["rows"]
        result["stages"][stage] = dict(candidates=candidates,
            application_expected=[expected(r) for r in app["stages"][stage]["application"]["rows"]],
            boost_features=[dict(id=r["witness"]["id"], name=r["witness"]["name"], source_nature="NONE",role="",
                values={k: r["witness"][source] for k,source in [("magnitude","magnitude"),("eligible_fraction","eligible_fraction"),("predicate_breadth","predicate_breadth"),("selection_extent","selection_extent"),("target_exists","target_exists"),("availability","temporal_initial")]},
                scope_shares=[0,0,0], extra_scope_shares=[0,0,0], evidence={}) for r in rows],
            boost_expected=[expected(r) for r in rows])
        for feature in result["stages"][stage]["boost_features"]:
            feature["values"]={k: float(v) for k,v in feature["values"].items()}
    spec=importlib.util.spec_from_file_location("focal_oracle",ROOT/"tools/analyse-mechanical-cc-focal.py")
    f=importlib.util.module_from_spec(spec);spec.loader.exec_module(f)
    refs,_=f.app_witnesses(data,"MAX")
    result["synthetics"]=[]
    result["boost_experiments"]=[dict(name=name,features=[boost_feature(r) for r in experiment["result"]["rows"]],expected=[expected(r) for r in experiment["result"]["rows"]]) for name,experiment in boost["experiments"].items()]
    for name,definitions,kw in [
        ("direct-main",f.direct()+f.rate(selection="RANDOM",quantity=1),{}),
        ("rate-main",f.rate()+f.direct(selection="RANDOM",quantity=1),{}),
        ("proc",f.direct()+f.rate(selection="RANDOM",quantity=1,proc=35),{}),
        ("balanced",f.rate(4,150)+f.direct(selection="RANDOM",quantity=1),dict(growth=90,speed=600,agility=200)),
    ]:
        fixture=f.fixture(data,name,definitions,**kw)
        witnesses,_=f.app_witnesses(fixture,"MAX")
        evaluated=f.m.evaluate_apps(witnesses,refs+witnesses,f.WEIGHTS)
        result["synthetics"].append(dict(name=name,candidates=compact(fixture["candidates"]),expected=[expected(r) for r in evaluated["rows"]]))
    target=ROOT/"crates/application/tests/fixtures/cc-policy-oracle.json"
    target.parent.mkdir(parents=True,exist_ok=True)
    target.write_text(json.dumps(result,ensure_ascii=False,separators=(",",":"))+"\n",encoding="utf-8")
    print(f"Oracle: {target}, {target.stat().st_size} bytes")


if __name__=="__main__":main()
