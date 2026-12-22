"""Check CSV consistency and print V1 medians. Uses only Python's standard library."""
from pathlib import Path
from statistics import median
from collections import defaultdict
import sys, csv

root = Path(__file__).resolve().parents[1]
def group(path):
    groups = defaultdict(list)
    scores = {}
    with path.open(encoding='utf-8-sig', newline='') as f:
        for r in csv.DictReader(f):
            key = (r['image'], int(r['L']), int(r['slider']))
            score = int(r['score'])
            if scores.setdefault(key,score) != score:
                raise ValueError(f"score mismatch: {key}")
            groups[key + (r['mode'],)].append(float(r['ms']))
    return groups, scores

v1, old = group(root/'experiments/v1.csv')
current, new = group(root/'experiments/current.csv')
if sum(map(len,v1.values())) != 75 or sum(map(len,current.values())) != 9:
    raise ValueError("unexpected row count")
for k in old.keys() & new.keys():
    if old[k] != new[k]:
        raise ValueError(f"cross-version score mismatch: {k}")
out = csv.writer(sys.stdout,lineterminator='\n')
out.writerow(['image','L','slider','mode','n','median_ms','original_over_mode','score'])
for key,times in sorted(v1.items()):
    t = median(times)
    base = v1.get(key[:3]+('original',))
    ratio = f'{median(base)/t:.3f}' if base else ''
    out.writerow([*key,len(times),f'{t:.3f}',ratio,old[key[:3]]])
