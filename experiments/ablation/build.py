"""Build a private copy using the repository's Cargo dependencies. No source edits."""
from pathlib import Path
import argparse
import os
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[1]
WORK = REPO / "target" / "ablation"
BASE = WORK / "Kobify"
IMAGES = ["wisetree", "blackhole", "cat", "colorful"]
VERSIONS = ["full", "no_sparse", "no_auction", "no_heap", "no_prune"]
EXE = ".exe" if os.name == "nt" else ""


def prepare(folder):
    path = WORK / folder
    for name in ("runtime", "inputs"):
        (path / name).mkdir(parents=True, exist_ok=True)
    shutil.copytree(HERE / folder / "code", path / "code", dirs_exist_ok=True)
    for img in IMAGES:
        shutil.copyfile(REPO / "presets" / img / "source.png", path / "inputs" / (img + ".png"))
    shutil.copyfile(REPO / "materials/evidence/manba.jpg", path / "inputs/manba.jpg")
    return path


def build():
    single = prepare("single-module")
    reverse = prepare("leave-one-out")
    for dest in (BASE, reverse / "Kobify"):
        shutil.copytree(REPO / "src/app/calculate", dest / "src/app/calculate", dirs_exist_ok=True)
        shutil.copyfile(REPO / "src/app/preset.rs", dest / "src/app/preset.rs")
    subprocess.run([sys.executable, "code/derive.py"], cwd=reverse, check=True)

    # Stage a manifest with exactly the original dependencies and no GUI entry.
    manifest = (REPO / "Cargo.toml").read_text(encoding="utf8")
    manifest = "\n".join(line for line in manifest.splitlines() if not line.startswith("default-run"))
    targets = {"ablate": "single-module/code/bench.rs", "verify": "single-module/code/verify.rs",
               "compare": "leave-one-out/code/compare.rs"}
    for name, file in targets.items():
        manifest += f'\n[[bin]]\nname = "{name}"\npath = "{file}"\n'
    (WORK / "Cargo.toml").write_text(manifest + "\n[workspace]\n", encoding="utf8")
    shutil.copyfile(REPO / "Cargo.lock", WORK / "Cargo.lock")

    def compile_bin(name, out, flags=()):
        cmd = ["cargo", "rustc", "--locked", "--release", "--target-dir", str(WORK / "build"),
               "--bin", name, "--", "-A", "unexpected_cfgs", *flags]
        subprocess.run(cmd, cwd=WORK, check=True)
        shutil.copyfile(WORK / "build/release" / (name + EXE), out)
        out.chmod(0o755)

    for name in ("ablate", "verify"):
        compile_bin(name, single / "runtime" / (name + EXE))
    for mode in VERSIONS:
        compile_bin("compare", reverse / "runtime" / (mode + EXE),
                    ["--cfg", "measure", "--cfg", mode])


def smoke():
    for image in IMAGES:
        scores = []
        for mode in ["original", "sparse", "auction", "heap", "prune"]:
            result = subprocess.check_output([WORK / "single-module/runtime" / ("ablate" + EXE), "32", image, mode],
                                             cwd=WORK / "single-module", text=True)
            scores.append(int(result.strip().split(",")[1]))
        for mode in VERSIONS:
            result = subprocess.check_output([WORK / "leave-one-out/runtime" / (mode + EXE), "32", image],
                                             cwd=WORK / "leave-one-out", text=True)
            label, ns, score, *_ = result.strip().split(",")
            assert label == mode and int(ns) > 0
            scores.append(int(score))
        assert len(set(scores)) == 1, (image, scores)
        print(image, scores[0], "OK")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--smoke-only", action="store_true", help="test already built programs")
    if not parser.parse_args().smoke_only:
        build()
    smoke()
