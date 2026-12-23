## Why

Answers come from the terminal, from defaults and from a file. All three must
give the same value, be limited to what is tested and be safe to write into
files.

## What Changes

- The answers file format, its validation and its stored form are built.
- The question tree is walked by one piece of code for all three ways in.
- Terminal questions with arrow keys, typing and a way back.
- A platform without a tested module is not asked about, and the tool says
  what it can create today.
- A short name is derived from the project name, Vietnamese letters included.

## Capabilities

### Modified Capabilities

- `answers-file`: names, schema versions, answers of an existing project.
- `question-flow`: terminal behavior, repeated questions per service, what is
  said when nothing is offered.

## Impact

New crates for answers and questions, the terminal part of the command, and a
message catalog.
