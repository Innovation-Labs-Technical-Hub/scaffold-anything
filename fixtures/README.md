# Fixture catalog and modules

Small modules that exercise the engine: merging, requirements, conflicts,
placement per service, libraries, contracts and the backend-as-a-service
branch. They are read by tests and by `cargo xtask matrix`, are not embedded
in the binary and are never offered to a user. The stack names (`alpha`,
`beta`, `gamma`) stand for no real tool.
