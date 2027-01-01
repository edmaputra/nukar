# PR bodies

Pull request bodies follow the repo's Summary / Evidence / Merge Danger structure and may include Mermaid diagrams.

## Mermaid rules

GitHub renders Mermaid, but semicolons inside `sequenceDiagram` message text are parsed as statement separators and break rendering with "Unable to render rich display". PR #20 hit this.

- Do not use `;` anywhere inside a Mermaid code block. Split statements onto separate lines and replace semicolons in prose with commas.
- Keep message and edge labels short and plain. Avoid parentheses, pipes, and colons in labels where possible.
- Prefer simple `sequenceDiagram` / `flowchart` diagrams.
- Use `<br/>` for line breaks inside a single label if needed.

Validate a draft body before running `gh pr create` or `gh pr edit`:

```bash
scripts/check-pr-body.sh /tmp/pr-body.md
```

The script rejects any semicolon inside a fenced `mermaid` block.
