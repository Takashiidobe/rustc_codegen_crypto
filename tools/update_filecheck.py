#!/usr/bin/env python3
"""Regenerate the FILECHECK-BEGIN/END blocks in tests/fixtures/*.rs.

MIR and ASM blocks are checked by tests/filecheck.rs. The RUSTC-ASM block is
stock rustc/LLVM output for comparison only; the harness never checks it.
Hand-written checks (e.g. CT-NOT) live outside the blocks and are left alone.
"""

import argparse
import difflib
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "tests" / "fixtures"

BLOCK = re.compile(r"(?ms)^// FILECHECK-BEGIN (\S+)[^\n]*\n.*?^// FILECHECK-END \1[^\n]*\n?")
CRATE_HASH = re.compile(r"Cs[0-9A-Za-z]+_")
ASM_LABEL = re.compile(r"^([^\s.#][^\s:]*):\s*(?:#.*)?$")
TRAILING_COMMENT = re.compile(r"\s+#.*$")
ASM_INDENT = "    "


def escape(line):
    line = line.replace("{{", "{{\\{\\{}}").replace("[[", "{{\\[\\[}}")
    return CRATE_HASH.sub("Cs{{[0-9A-Za-z]+}}_", line)


def mir_functions(text):
    """Split the backend's per-instance MIR dump on its `// symbol:` headers."""
    return [chunk.rstrip("\n").splitlines()[1:] for chunk in text.split("// symbol: ")[1:]]


def asm_functions(text, drop_scrub=False):
    funcs, current = [], None
    for line in text.splitlines():
        label = ASM_LABEL.match(line)
        if label:
            current = [label.group(1) + ":"]
            funcs.append(current)
            continue
        if current is None:
            continue
        if drop_scrub and "# no-residue" in line:
            continue
        stripped = TRAILING_COMMENT.sub("", line.strip())
        if stripped.startswith((".size", ".Lfunc_end")):
            current = None
        elif stripped.endswith(":"):
            current.append(stripped)
        elif stripped and not stripped.startswith(("#", ".")):
            current.append(ASM_INDENT + stripped)
    return funcs


def mca_functions(funcs, llvm_mca, mcpu):
    """Run llvm-mca loop simulation on each function's instruction body (excluding `ret`)."""
    out = []
    for body in funcs:
        insts = [line.strip() for line in body[1:] if line.strip() and line.strip() != "ret"]
        if not insts or any(i.endswith(":") or i.startswith("j") for i in insts):
            continue
        asm = ".intel_syntax noprefix\n" + "\n".join(insts) + "\n"
        cpu = "skylake-avx512" if mcpu == "skylake" and any("zmm" in i for i in insts) else mcpu
        res = subprocess.run(
            [llvm_mca, f"-mcpu={cpu}", "-all-views=false", "-summary-view"],
            input=asm,
            text=True,
            capture_output=True,
            check=True,
        )
        summary = [ASM_INDENT + line for line in res.stdout.splitlines() if line.strip()]
        out.append([body[0], *summary])
    return out


def normalize(line):
    """Keep indentation as structure; collapse padding inside the line, as FileCheck does."""
    expanded = line.expandtabs(4)
    indent = len(expanded) - len(expanded.lstrip())
    return " " * indent + " ".join(expanded.split())


def render(prefix, funcs, note=""):
    lines = [f"// FILECHECK-BEGIN {prefix}{note}"]
    label = f"// {prefix}-LABEL: "
    for body in funcs:
        lines.append(label + escape(normalize(body[0])))
        for line in body[1:]:
            if line.strip():
                lines.append(f"// {prefix}-NEXT:".ljust(len(label)) + escape(normalize(line)))
            else:
                lines.append(f"// {prefix}-EMPTY:")
    lines.append(f"// FILECHECK-END {prefix}")
    return "\n".join(lines) + "\n"


def update(source, blocks):
    for prefix, block in blocks:
        existing = [m for m in BLOCK.finditer(source) if m.group(1) == prefix]
        if existing:
            match = existing[0]
            source = source[: match.start()] + block + source[match.end() :]
        else:
            source = source.rstrip("\n") + "\n\n" + block
    return source


def dump_outputs(dump):
    env = dict(os.environ, CT_FILECHECK_DUMP=str(dump))
    subprocess.run(
        ["cargo", "test", "--quiet", "--test", "filecheck"],
        cwd=ROOT,
        env=env,
        check=True,
        stdout=subprocess.DEVNULL,
    )


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("fixtures", nargs="*", type=Path, help="fixtures to update (default: all)")
    parser.add_argument("--check", action="store_true", help="print a diff and fail instead of writing")
    parser.add_argument("--mcpu", default="skylake", help="CPU model for llvm-mca (default: skylake)")
    args = parser.parse_args(argv)

    llvm_mca = os.environ.get("LLVM_MCA") or shutil.which("llvm-mca")
    fixtures = [p.resolve() for p in args.fixtures] or sorted(FIXTURES.glob("*.rs"))
    stale = False
    with tempfile.TemporaryDirectory() as dump:
        dump = Path(dump)
        dump_outputs(dump)
        for fixture in fixtures:
            name = fixture.stem
            our_s = (dump / f"{name}.s").read_text()
            our_asm = asm_functions(our_s)
            our_mca_asm = asm_functions(our_s, drop_scrub=True)
            rustc_asm = asm_functions((dump / f"{name}.rustc.s").read_text())
            blocks = [
                ("MIR", render("MIR", mir_functions((dump / f"{name}.mir").read_text()))),
                ("ASM", render("ASM", our_asm)),
                (
                    "RUSTC-ASM",
                    render(
                        "RUSTC-ASM",
                        rustc_asm,
                        " (advisory: stock rustc/LLVM output, not checked)",
                    ),
                ),
            ]
            if llvm_mca:
                blocks.extend([
                    (
                        "MCA",
                        render(
                            "MCA",
                            mca_functions(our_mca_asm, llvm_mca, args.mcpu),
                            f" (advisory: llvm-mca -mcpu={args.mcpu}, not checked)",
                        ),
                    ),
                    (
                        "RUSTC-MCA",
                        render(
                            "RUSTC-MCA",
                            mca_functions(rustc_asm, llvm_mca, args.mcpu),
                            f" (advisory: stock rustc/LLVM llvm-mca -mcpu={args.mcpu}, not checked)",
                        ),
                    ),
                ])
            old = fixture.read_text()
            new = update(old, blocks)
            if old == new:
                continue
            stale = True
            rel = fixture.relative_to(ROOT)
            if args.check:
                sys.stdout.writelines(difflib.unified_diff(old.splitlines(True), new.splitlines(True), str(rel), str(rel)))
            else:
                fixture.write_text(new)
                print(f"updated {rel}")
    return 1 if stale and args.check else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
