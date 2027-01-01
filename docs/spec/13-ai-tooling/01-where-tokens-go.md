# 13.1 Where tokens go today

| Step | What an assistant does today | Kavach tool | Saves |
|---|---|---|---|
| Find code | Text search, then read whole files to understand the hits | `kavach query` (13.2) | The reading |
| Understand code | Read the file and everything it imports | `kavach outline`, `kavach context` (13.3, 13.4) | Bodies it doesn't need |
| Change code | Rewrite or diff a file, repeating surrounding lines | `kavach edit` (13.5) | Repeated context |
| Fix errors | Read long messages, guess a fix, try again | Errors with fixes (13.6) | Retries |
| Test | Write test files for each scenario | Generated tests (chapter 11) | Test code |
| Learn the language | Read docs and examples | `llms.txt` (13.8) | Most of the docs |
