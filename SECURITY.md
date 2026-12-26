# Security

Report a vulnerability in private, with
[GitHub security advisories](https://github.com/bodenberg/appdimens-rust/security/advisories/new). Please do not open a
public issue.

What the crate promises:

- There is no `unsafe` code: `forbid(unsafe_code)` makes the compiler refuse it.
- No number, text or document makes it panic. Bad sizes become 0 or 1, and bad text becomes an error.
- Formulas and JSON are data. They have no loops and no access to your program, and their depth is limited, so they do
  not exhaust the stack. The size of the text is yours to limit.
