"""How much of a program each part is: `parts.py program [depth]`. The program needs its symbols."""

import re
import subprocess
import sys
from collections import Counter

program = sys.argv[1]
print("sections:")
sections = {}
for line in subprocess.run(["llvm-size", "-A", program], capture_output=True, text=True).stdout.splitlines():
    p = line.split()
    if len(p) == 3 and p[1].isdigit():
        sections[p[0]] = int(p[1])
for name, size in sorted(sections.items(), key=lambda s: -s[1])[:12]:
    print(f"  {size:>9}  {name}")

parts, crates, biggest = Counter(), Counter(), []
seen = set()
out = subprocess.run(["llvm-nm", "-S", "--demangle", program], capture_output=True, text=True).stdout
for line in out.splitlines():
    m = re.match(r"([0-9a-f]+) ([0-9a-f]+) (\w) (.*)", line)
    if not m or m[3] in "bBdD" or m[1] in seen:
        continue
    seen.add(m[1])
    size, name, kind = int(m[2], 16), m[4], m[3]
    ours = re.search(r"\b(ruin|tiny)(?:\[[0-9a-f]+\])?::((?:r#)?\w+)(?:::(\w+))?(?:::(\w+))?", name)
    if kind in "rR":
        part = crate = "tables: " + name.split("::")[-1][:40]
    elif ours:
        crate = ours[1]
        deep = [ours[2]]
        if ours[2] in ("flow", "style", "paint", "document", "layout") and ours[3]:
            deep.append(ours[3])
        if ours[3] == "compute" and ours[4]:
            deep.append(ours[4])
        part = f"{ours[1]}::" + "::".join(deep)
    else:
        first = re.search(r"\b([a-z_][a-z0-9_]*)(?:\[[0-9a-f]+\])?::", name)
        part = crate = first[1] if first else "other"
    parts[part] += size
    crates[crate] += size
    biggest.append((size, name))
print("by crate:")
for name, size in crates.most_common(28):
    print(f"  {size:>9}  {name}")
print("by module:")
for name, size in parts.most_common(70):
    print(f"  {size:>9}  {name}")
print("biggest functions:")
for size, name in sorted(biggest, reverse=True)[:25]:
    print(f"  {size:>9}  {name[:150]}")
