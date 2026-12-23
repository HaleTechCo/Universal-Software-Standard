## Universal Software Standard (USS)

This project follows the Universal Software Standard (USS). The version of USS
is the version that `.uss/record.yaml` pins.

- Before you change the project, run `uss applicable --full .uss/record.yaml`.
  Save its output to a file outside the project. Read the rules one area at a
  time.
- For the recommended tools, read the intro of each module of the stack with
  `uss show`, such as `uss show standard/modules/languages/go.md`.
- Run `uss applicable --roadmap .uss/record.yaml` to see the rules that each
  planned item brings in.
- Before you build a planned item, read the text of those rules with
  `uss applicable --roadmap --full .uss/record.yaml`.
- When a planned item is built, tell the developer, so that it moves out of
  `planned`.
- Follow every applicable MUST and MUST NOT rule. A deviation from one makes
  the project not compliant.
- Follow every applicable SHOULD and SHOULD NOT rule. Skip one only if the
  record lists a reason or a Standard Deviation for it.
- Do not change `facts`, `planned`, `decisions`, or `deviations` in the record
  without the developer.
- To audit the project, follow "Audit an existing project" in the output of
  `uss show AGENTS.md`.

### Agent conduct

- Do not reduce the scope of a task without telling the developer.
- Report only results that you saw from commands that you ran. The result in
  CI decides whether a check passes.
- Do not change files, settings, or systems outside the task.
- Do not turn off a check or skip a test to make it pass.
