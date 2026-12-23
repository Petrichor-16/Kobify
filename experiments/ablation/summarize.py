"""Verify published trials and rebuild summary.csv. Optional --rerun uses target/ablation."""
import argparse
import csv
from pathlib import Path
from statistics import median, mean, stdev
from math import isclose

BASE = Path(__file__).resolve().parent
IMAGES = ["wisetree", "blackhole", "cat", "colorful"]
DESIGNS = {
    "single-module": ([64, 128], ["original", "sparse", "auction", "heap", "prune"]),
    "leave-one-out": ([88, 128, 168], ["full", "no_sparse", "no_auction", "no_heap", "no_prune"])
}


def read(f):
    with f.open(encoding="utf-8-sig", newline="") as fp:
        return list(csv.DictReader(fp))


def compute(root=BASE):
    reference = {(int(d["size"]), d["source"]): int(d["score"])
                 for d in read(BASE / "single-module/certificates.csv")
                 if d["permutation"] == "OK" and d["score"] == d["dual_sum"]
                 and int(d["checked_constraints"]) == int(d["size"]) ** 4}
    assert len(reference) == 8
    result = []
    for design, (sizes, modes) in DESIGNS.items():
        first = design == "single-module"
        for size in sizes:
            folder = root / design / f"{size}x{size}"
            if root == BASE:
                data = read(folder / "trials.csv")
                stats = read(folder / "summary.csv")
                pairs = read(folder / "paired.csv")
                assert len(stats) == 20 and len(pairs) == 48
            else:
                data = [d for f in (folder / "raw").glob("*.csv") for d in read(f)]
            assert len(data) == 60, folder
            records = {}
            for d in data:
                i, mode, r = d["source"], d["mode"], int(d["repeat"])
                key = (i, mode, r)
                assert key not in records and i in IMAGES and mode in modes and r in (1, 2, 3)
                assert int(d["size"]) == size and d["target"] == "manba.jpg"
                assert int(d["slider"]) == 13 and int(d["p"]) == 1664 // size
                assert int(d["order"]) == 1 + (modes.index(mode) - IMAGES.index(i) - 2*(r-1)) % 5
                assert d["permutation"] == "OK" and int(d["elapsed_ns"]) > 0
                assert int(d["elapsed_ns"])/1e9 == float(d["elapsed_s"])
                assert reference.setdefault((size, i), int(d["score"])) == int(d["score"])
                if first:
                    assert int(d["cpu"]) == 2 * (IMAGES.index(i) + 4*(r-1))
                else:
                    assert d["dual"] == "OK"
                    assert all(int(d[k[3:]]) == int(mode != k) for k in modes[1:])
                records[key] = int(d["elapsed_ns"])
            for j, mode in enumerate(modes):
                times, centers = [], []
                for h, img in enumerate(IMAGES):
                    seq = [records[img, mode, r] for r in (1, 2, 3)]
                    centers.append(median(seq))
                    times.extend(seq)
                    if root != BASE:
                        continue
                    row = stats[5*h+j]
                    assert row["源图"] == img and int(row["总代价" if first else "匹配总代价"]) == reference[size, img]
                    assert all(float(row[f"第{r}次(s)"]) == seq[r-1]/1e9 for r in (1, 2, 3))
                    for name, fn in [("中位数", median), ("均值", mean), ("样本标准差", stdev)]:
                        assert isclose(float(row[name+"(s)"]), fn(seq)/1e9, abs_tol=1e-10)
                    if j:
                        sub = [p for p in pairs if p["源图"] == img and
                               p["单模块" if first else "版本"] == row["版本"]]
                        assert sorted(int(p["轮次"]) for p in sub) == [1, 2, 3]
                        for pair in sub:
                            r = int(pair["轮次"])
                            base = records[img, modes[0], r]
                            effect = (base - seq[r-1]) * (1 if first else -1)
                            assert isclose(float(pair["节省(s)" if first else "增加(s)"]), effect/1e9, abs_tol=1e-10)
                total = sum(centers)
                if not j:
                    baseline = total
                # Preserve direction explicitly. Positive savings in A, positive overhead in B.
                diff = (baseline-total) * (1 if first else -1)
                result.append([design, size, modes[0], mode, *[x/1e9 for x in centers],
                               total/1e9, "saved" if first else "added", diff/1e9,
                               round(100*diff/baseline, 6), round(total/baseline, 8),
                               round(sum(times)/3e9, 9), sum(times)/1e9, len(times)])
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rerun", action="store_true", help="read fresh raw files after both reruns")
    root = BASE.parents[1] / "target/ablation" if parser.parse_args().rerun else BASE
    results = compute(root)
    with (root / "summary.csv").open("w", encoding="utf-8-sig", newline="") as fp:
        out = csv.writer(fp, lineterminator="\n")
        out.writerow(["design", "size", "control", "mode", *[i+"_median_s" for i in IMAGES],
                      "median_total_s", "effect", "effect_s", "effect_pct", "time_over_control",
                      "mean_total_s", "all_12_runs_s", "n"])
        out.writerows(results)
    print(f"{sum(row[-1] for row in results)} trials verified. Output: {root / 'summary.csv'}")
