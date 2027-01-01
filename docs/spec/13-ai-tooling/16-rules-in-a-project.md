# 13.16 Rules for AI tools in every project

An AI assistant reads a project's `AGENTS.md` at the start of each session; Claude Code reads `CLAUDE.md`. Without a word there, it opens whole files and searches them as text, because it doesn't know this chapter's commands.

**`kavach new`** writes both files:

- **`AGENTS.md`** has the rules: where a short guide to the language is, and which command finds, reads, changes and checks code. It is under 600 tokens, as every session pays for it.
- **`CLAUDE.md`** has one line, `@AGENTS.md`, which reads the other file. So the rules are written once.

They are the developer's files from then on: change them, add the project's own rules, or delete them. No command needs them, and none changes them later.

A project made inside another project or workspace gets neither: the rules belong at the top, and the assistant has read them there.

**`kavach ai-rules`** writes them in a project that is already there, beside the nearest `kavach.toml`:

```
kavach ai-rules
wrote AGENTS.md
wrote CLAUDE.md
```

- **A file that is there is never changed by it.** It says so, and ends with exit code 1 when that file has no such rules yet: `AGENTS.md is yours, so it was left as it is: kavach ai-rules --append adds the rules at its end`.
- **`--append`** adds the rules at the end of an `AGENTS.md` that is there, and the line `@AGENTS.md` at the end of such a `CLAUDE.md`. What the file held stays, byte for byte.
- **A file that has them already is left alone,** with `--append` too: an `AGENTS.md` with the heading `# Kavach: rules for AI tools`, whatever stands under it, and a `CLAUDE.md` that names `@AGENTS.md`. For the rules of a newer Kavach, delete that part and run it again.
