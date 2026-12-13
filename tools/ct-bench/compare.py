import argparse
import json
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description="Compare ct-bench chain timing differences")
    parser.add_argument("reports", type=Path, nargs="+")
    args = parser.parse_args()
    cases = {}
    columns = []
    for i, path in enumerate(args.reports, 1):
        report = json.loads(path.read_text())
        if report["schema"] != 1 or not report["controls_ok"]:
            parser.error(f"{path} has an incompatible schema or failed controls")
        host = report["host"]
        print(f"{i}: {host['model_name']} CPU {host['cpu']} microcode {host['microcode']} "
              f"chain {report['chain_length']} seed {report['seed']} ({path.name})")
        column = {}
        for row in report["results"]:
            name = row["case"]
            reverse = report["swapped"] and not name.startswith("control.")
            a, b = (row["b"], row["a"]) if reverse else (row["a"], row["b"])
            key = (row["code"], a, b)
            if cases.setdefault(name, key) != key:
                parser.error(f"{path} has different operands or code for {name}")
            status = row["status"]
            if status in ("ok", "no-signal", "investigate"):
                delta = row["delta_ticks"] * (-1 if reverse else 1)
                column[name] = f"{delta:+.3f}" + ("*" if status == "investigate" else "")
            else:
                column[name] = status
        columns.append(column)

    print("\nA minus B in TSC ticks per chain, corrected for --swap. * means investigate.")
    print(f"{'case':20}", *(f"{i:>13}" for i in range(1, len(columns) + 1)))
    for name in cases:
        print(f"{name:20}", *(f"{c.get(name, '-'):>13}" for c in columns))


if __name__ == "__main__":
    main()
