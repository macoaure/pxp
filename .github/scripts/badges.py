#!/usr/bin/env python3
"""Generate static CI status and line-coverage SVG badges."""

import argparse
from html import escape
from pathlib import Path


COLORS = {
    "success": "#2c974b",
    "failure": "#cf222e",
    "cancelled": "#9a6700",
    "unknown": "#6e7781",
}


def line_coverage(path: Path) -> str:
    total = 0
    covered = 0

    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("DA:"):
            fields = line[3:].split(",")
            total += 1
            covered += int(fields[1]) > 0

    if total == 0:
        return "unknown"

    return f"{covered * 100 / total:.1f}%"


def badge(label: str, value: str, color: str) -> str:
    label_width = max(54, len(label) * 7 + 14)
    value_width = max(48, len(value) * 7 + 14)
    width = label_width + value_width
    title = escape(f"{label}: {value}")
    label_x = label_width / 2
    value_x = label_width + value_width / 2

    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="20" role="img" aria-label="{title}">
  <title>{title}</title>
  <rect width="{width}" height="20" rx="3" fill="#555"/>
  <rect x="{label_width}" width="{value_width}" height="20" rx="3" fill="{color}"/>
  <rect x="{label_width}" width="4" height="20" fill="{color}"/>
  <text x="{label_x}" y="14" fill="#fff" text-anchor="middle" font-family="Verdana,DejaVu Sans,sans-serif" font-size="11">{escape(label)}</text>
  <text x="{value_x}" y="14" fill="#fff" text-anchor="middle" font-family="Verdana,DejaVu Sans,sans-serif" font-size="11">{escape(value)}</text>
</svg>
'''


def generate_badges(output: Path, lint: str, test: str, coverage: str) -> None:
    output.mkdir(parents=True, exist_ok=True)
    states = {lint, test}

    if "failure" in states:
        status, color = "failing", COLORS["failure"]
    elif "cancelled" in states:
        status, color = "cancelled", COLORS["cancelled"]
    elif states == {"success"}:
        status, color = "passing", COLORS["success"]
    else:
        status, color = "pending", COLORS["unknown"]

    (output / "workflow.svg").write_text(
        badge("workflow", status, color), encoding="utf-8"
    )
    (output / "coverage.svg").write_text(
        badge(
            "coverage",
            coverage,
            "#007ec6" if coverage != "unknown" else COLORS["unknown"],
        ),
        encoding="utf-8",
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)

    coverage_parser = subparsers.add_parser("coverage")
    coverage_parser.add_argument("lcov", type=Path)

    generate_parser = subparsers.add_parser("generate")
    generate_parser.add_argument("--output", type=Path, required=True)
    generate_parser.add_argument("--lint", required=True)
    generate_parser.add_argument("--test", required=True)
    generate_parser.add_argument("--coverage", default="unknown")

    args = parser.parse_args()
    if args.command == "coverage":
        print(line_coverage(args.lcov))
    else:
        generate_badges(args.output, args.lint, args.test, args.coverage or "unknown")


if __name__ == "__main__":
    main()
