"""Build the POD function sections from docs/perl.md."""

import re
from pathlib import Path

doc = Path("docs/perl.md").read_text().split("\n")
start = next(i for i, line in enumerate(doc) if line.startswith("### `legendre_p`"))
end = next(i for i, line in enumerate(doc) if line.startswith("## Errors"))
secs = []
cur = None
for line in doc[start:end]:
    m = re.match(r"### `(\w+)`", line)
    if m:
        cur = [m.group(1), []]
        secs.append(cur)
    elif cur:
        cur[1].append(line)


def clean(s: str) -> str:
    """Turn Markdown inline text into POD text."""
    s = re.sub(r"\[([^\]]*)\]\(#[^)]*\)", r"\1", s)
    s = re.sub(r"\[([^\]]*)\]\(([^)]*)\)", r"\1 (\2)", s)
    s = s.replace("**", "")
    return re.sub(r"`([^`]*)`", lambda m: f"C<< {m.group(1)} >>", s)


def flush(tbl: list, out: list) -> None:
    """Write the buffered table rows to out and empty the buffer."""
    if tbl:
        for row in tbl:
            c = [x.strip() for x in row.strip().strip("|").split("|")]
            out.append(clean(f"{c[0]}: type {c[1]}. Meaning: {c[3]} Limits: {c[4]}") + "\n")
        del tbl[:]


out = []
for name, lines in secs:
    out.append(f"=head2 {name}\n")
    fence = None
    tbl = []
    for raw in lines:
        if raw.startswith("```"):
            if fence is None:
                fence = raw[3:].strip()
                if fence == "text":
                    out.append("Output:\n")
            else:
                fence = None
                out.append("")
            continue
        if fence is not None:
            out.append("    " + raw if raw else "")
            continue
        if raw.startswith("|"):
            if raw.startswith(("| Name", "| ---")):
                continue
            tbl.append(raw)
            continue
        flush(tbl, out)
        if not raw.strip():
            continue
        text = raw.strip()
        if text.startswith("- **Method"):
            continue
        text = re.sub(r"^- \*\*([^*]+):\*\* ?", r"\1: ", text)
        if text.startswith("- "):
            out.append("Case: " + clean(text[2:]) + "\n")
            continue
        out.append(clean(text) + "\n")
    flush(tbl, out)
    out.append(f"=head2 {name}_f32\n")
    out.append(
        f"The single precision twin of C<< {name} >>. It takes the same arguments"
        " and has the limits of single precision.\n"
    )
Path(".scratch/funcs.pod").write_text("\n".join(out))
