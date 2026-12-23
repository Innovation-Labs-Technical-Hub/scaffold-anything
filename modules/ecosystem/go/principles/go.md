# Go

## What touches the outside is in one place

**Rule.** A library that opens a window, keeps a secret or talks to a system is
imported by one package. The others get it as an argument, behind a small
interface that they name themselves.

**Why.** The rest is then tested in milliseconds, without that system. And whoever
reviews what happens to a secret has one package to read.

**Checked by.** `golangci-lint run` (`depguard` in `.golangci.yml`). It sees only
the files of one system and one build, so what is made for several is linted for
each.

## An error is handled once

**Rule.** An error is returned with what was being done, or it is handled. Not
both, and never neither. Where nobody can do anything about it, the code says so.

**Why.** An error that is written to the log and also returned appears twice, and one
that is dropped appears as something else, somewhere else.

**Checked by.** `golangci-lint run` (`errcheck`, `errorlint`). Review.

## Packages say what they are for

**Rule.** A package has a short name for what it does and a comment that says so.
There is no package `utils`, `common` or `helpers`. What only this module uses is
in `internal/`.

**Why.** Its name stands in front of everything a package offers. And what is in
`internal/` can change without asking anybody.

**Checked by.** `golangci-lint run` (`revive`). Review.

## Versions are exact, and few

**Rule.** `go.mod` and `go.sum` are committed, and `go mod tidy` changes nothing in
them. A new module needs a reason that the standard library does not cover.

**Why.** Every module is code that runs with the rights of the user.

**Checked by.** `go test` and `go build` refuse a module without its sum. Review.
