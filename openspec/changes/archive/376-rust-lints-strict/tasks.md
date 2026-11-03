# Tasks

## 1. Clippy settings

- [x] 1. When clippy checks a #[test] function, unwrap is allowed there and nowhere else

## 2. Fix every clippy hit, one crate at a time

- [x] 2. When the harnesses kernel takes a piped child's stdout or stderr, it says why the pipe is there instead of unwrapping
- [x] 3. When storage kernel test helpers fail a setup step, they panic with expect and a reason instead of unwrap
- [x] 4. When vcs kernel test helpers fail a git setup step, they panic with expect and a reason instead of unwrap
- [x] 5. When loop kernel tests share a support module or fail a setup step, the allow and the panic both say why
- [x] 6. When sync kernel tests share a support module, its dead_code allow says why
- [x] 7. When archive feature test helpers fail a setup step, they panic with expect and a reason instead of unwrap
- [x] 8. When doctor feature test helpers fail a setup step, they panic with expect and a reason instead of unwrap
- [x] 9. When inbox feature test helpers fail a setup step, they panic with expect and a reason instead of unwrap
- [x] 10. When lint feature tests share a support module or fail a setup step, the allow and the panic both say why
- [x] 11. When report feature tests share a support module or fail a setup step, the allow and the panic both say why
- [x] 12. When approve feature tests share a support module, its dead_code allow says why
- [x] 13. When land feature tests share a support module, its dead_code allow says why
- [x] 14. When manual feature tests share a support module, its allow says why and it builds strings with format
- [x] 15. When plan feature tests include a shared module or build a message, the allow says why and strings use format
- [x] 16. When retry feature tests share a support module, its dead_code allow says why
- [x] 17. When run feature tests share support modules or build prompt text, every allow says why and strings use format
- [x] 18. When show feature land tests build expected text, they use format instead of adding strings
- [x] 19. When agents kernel tests write an override record, they build the line with format instead of adding strings
- [x] 20. When init feature tests build the expected config template, they use format instead of adding strings

## 3. Fix every rustdoc warning

- [x] 21. When the report feature's docs build, its public run doc links no private item
- [x] 22. When core's docs build, the event kind module's link to Event::kind resolves
- [x] 23. When the CLI app's docs build, its crate doc has no redundant link target

## 4. Turn the checks on

- [x] 24. When clippy checks the workspace, the eight new restriction lints are denied and ADR 023 says why
- [x] 25. When the Rust workspace is verified, a rustdoc warning fails it
- [x] 26. When the parity test checks the workspace calls before the parity step, it expects the rustdoc check between clippy and the tests
