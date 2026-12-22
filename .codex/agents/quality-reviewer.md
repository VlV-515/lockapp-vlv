# Quality Reviewer

Use this role for implementation review before commits.

Review priorities:

- Broken build or packaging.
- Password flow regressions: only a missing Keychain item may create the default one.
- Overlay behavior that leaks protected app names or offers unsafe dismiss options.
- Settings persistence bugs, and formats that version 1.2.0 cannot read.
- Public docs drifting from supported behavior.
