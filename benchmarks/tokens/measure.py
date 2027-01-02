"""Counts the tokens an AI spends on everyday steps: plain tools against `kavach` (spec 13.10).

usage: python measure.py <kavach> <copy of a project> [declarations]

The project is changed and put back, so give it a copy that git follows.
Needs the package `tiktoken`. What each side does is in README.md.
"""

import os
import random
import re
import shlex
import statistics
import subprocess
import sys
import zlib

import tiktoken

tool, root = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
most = int(sys.argv[3]) if len(sys.argv) > 3 else 40
tokens = tiktoken.get_encoding("o200k_base")
WINDOW = 60  # lines a careful reader asks for, from a declaration's first


def size(text):
    return len(tokens.encode(text, disallowed_special=()))


def kavach(line, code=""):
    """What `kv <line>` costs, with its answer; None when it fails."""
    done = subprocess.run([tool, *shlex.split(line)], cwd=root, input=code.encode(),
                          capture_output=True, timeout=600)
    answer = (done.stdout + done.stderr).decode("utf8", "replace").replace("\r\n", "\n")
    return None if done.returncode else size(f"kv {line}\n{code}") + size(answer)


def grep(pattern):
    """`grep -rnE` over the project: what it costs, and the lines it finds."""
    found = []
    for path, lines in files.items():
        for n, line in enumerate(lines, 1):
            if re.search(pattern, line):
                found.append((path, n, line))
    answer = "\n".join(f"{p}:{n}:{line}" for p, n, line in found)
    return size(f'grep -rnE "{pattern}" --include=*.kav .') + size(answer), found


def window(path, first, count):
    """Reading `count` lines of a file, numbered, as file tools print them."""
    shown = files[path][first - 1:first - 1 + count]
    return size(f"read {path} offset={first} limit={count}") + size(
        "\n".join(f"{first + i}\t{line}" for i, line in enumerate(shown)))


def swap(path, old, new):
    """A file tool's edit: the old text, the new text and a short answer."""
    return size(f"edit {path}\n{old}\n{new}") + size(f"The file {path} has been updated.")


def put_back():
    subprocess.run(["git", "checkout", "-q", "."], cwd=root, check=True)


files = {}
tracked = subprocess.run(["git", "ls-files", "*.kav"], cwd=root, capture_output=True, check=True)
for name in tracked.stdout.decode().split():
    path = os.path.join(root, name)
    with open(path, encoding="utf8") as f:
        files[name] = f.read().split("\n")

declared = []
for path, lines in files.items():
    for n, line in enumerate(lines, 1):
        fn = re.match(r"(?:pub(?:\(out\))? )?fn (\w+)", line)
        if fn and ".test." not in path and "/src/" in "/" + path and "tests/" not in path:
            end = next(i for i in range(n, len(lines)) if lines[i] == "}") + 1 if line[-1] != "}" else n
            module = ("/" + path).split("/src/")[1][:-4].replace("/", ".")
            if module == "lib":  # a library's own module has its package's name
                with open(f"{root}/{path[:-len('src/lib.kav')]}kavach.toml", encoding="utf8") as f:
                    module = re.search(r'name = "(.+?)"', f.read())[1]
            declared.append((path, module, fn[1], n, end))
random.seed(1)
random.shuffle(declared)

rows = {}


def row(task, plain, ours):
    if ours is None:
        refused.setdefault(task, []).append(place)
    else:
        rows.setdefault(task, []).append((plain, ours))


refused = {}
whole_test = kavach("test")  # what an AI runs when it can't name one part
for path, module, name, first, end in declared[:most]:
    place = f"{module}.{name}"
    look, _ = grep(rf"fn {name}\b")
    row("Read a function", look + window(path, first, WINDOW), kavach(f"read {place}"))

    every, found = grep(rf"\b{name}\b")
    row("Who uses it", every, kavach(f"callers {place}"))

    if whole_test is not None:
        row("Test it", whole_test, kavach(f"t {place}"))

    new = f"{name}_next"
    edits = sum(swap(p, line, re.sub(rf"\b{name}\b", new, line)) for p, _, line in found)
    row("Rename it", every + edits, kavach(f"rename {place} {new}"))
    put_back()

    # One line of its body gets a comment above it.
    if end - first > 2:
        line = files[path][first]
        space = line[:len(line) - len(line.lstrip())]
        read = look + window(path, first, WINDOW)
        code = f"{space}// Checked again.\n"
        answer = subprocess.run([tool, "read", place], cwd=root, capture_output=True).stdout.decode()
        at = re.match(r"(.*):(\d+)-(\d+)#(\w+)", answer)
        if at:
            mark = answer.split("\n")[0].strip()
            edit = kavach(f"edit before {mark}/{first + 1}", code)
            row("Read it, change one line", read + swap(path, line, code + line),
                None if edit is None else kavach(f"read {place}") + edit)
            put_back()

        # The same line, found by its longest word, and that word changed.
        words = re.findall(r"[A-Za-z_]\w{2,}", line)
        if words and "'" not in line and '"' not in line:
            word = max(words, key=len)
            found = kavach(f"read {place} --find {word}")
            edit = kavach(f"edit text {place} '{line.strip()}' '// Checked again.\n{space}{line.strip()}'")
            row("Find one line of it, change it", read + swap(path, line, code + line),
                None if None in (found, edit) else found + edit)
            put_back()

for path in sorted({d[0] for d in declared[:most]}):
    text = files[path]
    row("See what a module has", window(path, 1, len(text)), kavach(f"outline {path} --short"))

print("| Step | Times | Plain tools | Kavach | Saved |")
print("|---|---|---|---|---|")
for task, pairs in rows.items():
    plain, ours = (sum(p[i] for p in pairs) for i in (0, 1))
    print(f"| {task} | {len(pairs)} | {plain / len(pairs):.0f} | {ours / len(pairs):.0f} | {100 - 100 * ours / plain:.0f}% |")
if refused:
    print("Refused:", refused)
