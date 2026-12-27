# Generation safety Specification

## Purpose

The guarantees that the tool never destroys a user's work and never leaves a
partial project. Design: `.design/engine/plan-and-apply.md`.

## Requirements

### Requirement: Write only into a safe target

The tool SHALL write a new project only into a directory that does not exist,
is empty, or holds nothing but a `.git` entry, and MUST refuse any other
directory unless it is a project the tool generated, identified by its
`.scaffold/` state.

#### Scenario: Non-empty directory refused

- **WHEN** the target directory contains a file and no `.scaffold/` state
- **THEN** the tool exits non-zero, writes nothing and names the directory

#### Scenario: New directory accepted

- **WHEN** the target directory does not exist
- **THEN** the tool creates it and writes the project

#### Scenario: Fresh Git repository accepted

- **WHEN** the target directory holds only `.git`
- **THEN** the tool writes the project and leaves `.git` untouched

#### Scenario: Target is not a directory

- **WHEN** the target is a file or a symbolic link that leads nowhere
- **THEN** the tool exits non-zero, writes nothing and names the target

#### Scenario: Unreadable state refused

- **WHEN** the target has a `.scaffold/` directory whose files are missing, damaged or name a path outside the project
- **THEN** the tool exits non-zero, writes nothing and names the file

#### Scenario: Files appear while the questions are open

- **WHEN** a file appears in the target directory while the tool waits for the user
- **THEN** the tool exits non-zero, writes nothing and names what it found

### Requirement: Plan before apply

Every change to an existing project MUST be shown as a plan listing each file
as create, unchanged, update, conflict, remove or orphan before anything
is written. Apply MUST do only what the plan says.

#### Scenario: Dry run

- **WHEN** the user runs a command with `--dry-run`
- **THEN** the plan is printed and no file changes

#### Scenario: File changed after the plan

- **WHEN** a file changes between the plan and the moment it would be replaced
- **THEN** the tool stops, restores what it had changed and names the file

### Requirement: Never overwrite a user's change

The tool MUST NOT overwrite a file whose content differs from the hash the
tool recorded when it last wrote it, and MUST NOT write through a symbolic
link inside the project. A run that kept such a file SHALL end with an exit
code of its own, so that a script notices it. A file the tool replaces SHALL
keep the permissions the user gave it.

#### Scenario: Changed file kept

- **WHEN** the user edited a generated file and the tool would change it
- **THEN** the file is left as is, the plan marks it as a conflict and the new version is written next to it with a `.scaffold-new` suffix, and the run ends with exit code 3

#### Scenario: Unchanged file updated

- **WHEN** a generated file still matches its recorded hash
- **THEN** the tool may update it

#### Scenario: Earlier new version still there

- **WHEN** a `.scaffold-new` file with other content already exists next to a conflict
- **THEN** it is left as is and the new version gets the next free numbered name

#### Scenario: Permissions kept

- **WHEN** the user changed the permissions of a generated file and the tool updates its content
- **THEN** the file has the new content and the user's permissions

#### Scenario: Directory replaced by a link

- **WHEN** a directory of the project was replaced by a symbolic link
- **THEN** the tool exits non-zero, names the link and writes nothing

### Requirement: No partial result

The tool SHALL stage all output in a temporary directory on the same file
system and move it into place only after every step succeeded; on any failure
it MUST leave the target as it was. A new project MUST appear in one step,
unless its directory cannot be replaced by a rename: the current directory, a
mount point, one that holds `.git`, or one whose parent is closed to the user.
A change to such a directory or to an existing project that is killed MUST be
undone by the next run.

#### Scenario: Failure during generation

- **WHEN** a merger fails after some files were rendered
- **THEN** the target directory is unchanged and the staging directory is removed

#### Scenario: Interrupted run

- **WHEN** the process is interrupted before the move
- **THEN** the target directory is unchanged

#### Scenario: Killed at any moment while creating

- **WHEN** the process is killed at any moment while it creates a project in a new directory or an empty one that a rename can replace
- **THEN** the target is either as it was or complete

#### Scenario: Killed while changing an existing directory

- **WHEN** the process is killed while it changes an existing project or fills a directory that cannot be replaced
- **THEN** the next run restores every file to what it was before it does anything else, and says so

#### Scenario: Something else beside a killed run

- **WHEN** a killed run left its staging directory and somebody put another file into it
- **THEN** the next run still restores every file, and keeps the other file

#### Scenario: Killed run that had moved the answers

- **WHEN** a run was killed after it moved the answers file away, and the next run is given that answers file
- **THEN** the files are restored before the answers are read

#### Scenario: Ctrl+C while writing

- **WHEN** the user presses Ctrl+C while files are written
- **THEN** the target is as it was and the staging directory is removed

#### Scenario: Disk full

- **WHEN** writing fails because no space is left
- **THEN** the tool exits non-zero, names the file, and leaves the target as it was and no staging directory

#### Scenario: Directory without write permission

- **WHEN** the tool may not write where the project would go
- **THEN** it exits non-zero, names the directory and leaves nothing behind

### Requirement: No scripts from modules

The engine MUST NOT run any program named by a module or an answers file
while generating.

#### Scenario: Manifest asks for a hook

- **WHEN** a module manifest contains a hook or script field
- **THEN** validation of the module fails

### Requirement: Only its own staging directory

The tool SHALL use a staging directory only when it made it itself or it is
empty, and MUST NOT follow a symbolic link in it. It MUST refuse one that
belongs to another user.

#### Scenario: Link where files are prepared

- **WHEN** the staging directory, or an entry of it that the tool uses, is a symbolic link
- **THEN** the tool exits non-zero, names the place, and changes nothing there or behind the link

#### Scenario: Directory of the user where files are prepared

- **WHEN** a directory of the user has the name of the staging directory
- **THEN** the tool exits non-zero, names it and changes nothing in it

### Requirement: One run per target

Two runs MUST NOT write to one target at the same time.

#### Scenario: Two runs at once

- **WHEN** two runs create the same project at the same time
- **THEN** one completes, the other exits non-zero, and the project is complete

#### Scenario: Two runs at once on an existing project

- **WHEN** two runs bring the same project up to date at the same time
- **THEN** at least one completes, one that planned for files the other changed exits non-zero, and the project is complete

#### Scenario: Another run still working

- **WHEN** the tool looks at a project that another run is changing
- **THEN** it says that another run is writing there, and not that one was killed

### Requirement: Surroundings reported

The tool SHALL say before writing when the target lies inside another Git
repository.

#### Scenario: Target inside another repository

- **WHEN** a parent directory of a new target is a Git repository
- **THEN** the review names that repository, and the project is still created after confirmation

### Requirement: Names the system cannot store

The tool SHALL refuse, before it writes anything, to create a directory with a
name that Linux, macOS or Windows cannot store, and SHALL say which name and
why. On Windows it MUST check the names as they were typed, before the system
reads them as other paths: a name that ends with a dot or a space is refused
even when Windows would open another directory with it, and so is a path that
starts with a drive letter and `:` followed by a name, with or without `.\` or
`./` between.

#### Scenario: Name the system cannot store

- **WHEN** the user names `con`, `a:b`, `nul/demo` or a name that ends with a dot as the new directory
- **THEN** the tool exits non-zero, names it with the reason, and writes nothing

### Requirement: Paths written without the Windows prefix

On Windows, a path the command writes MUST NOT start with `\\?\`: a full path on
a drive SHALL start with the drive, a path on a share with `\\` and the server,
and any other such path with `\\.\`. An argument that the command line parser
refuses and what is typed into a prompt are shown as typed, and text quoted from
a damaged record or from a file is left as it is.

#### Scenario: Paths of a new project

- **WHEN** `scaffold new` creates, shows or updates a project on Windows
- **THEN** the review, the plan and the closing message write its directory without the prefix

#### Scenario: Refusal that names a path

- **WHEN** `scaffold new` refuses on Windows and names a path that it does not quote as typed or from a file or record
- **THEN** the path is written without the prefix, also when it was typed with it

#### Scenario: Directory on a share

- **WHEN** a path of the system is on a share
- **THEN** it is written as `\\server\share\...`

#### Scenario: Long path

- **WHEN** a path is longer than 260 characters
- **THEN** it is written in full and without the prefix

### Requirement: End with the terminal

A run SHALL end within a few seconds after its terminal is gone or it is told to
end, whatever it waits for and whether or not a signal reaches it. What it
leaves MUST be what a stopped run leaves: nothing of a new project, unless that
is complete, and an existing project as it was or up to date.

#### Scenario: Terminal closed at a question

- **WHEN** the terminal is closed while a question is open
- **THEN** the command ends with the exit code of a stopped run, and nothing was created

#### Scenario: Terminal closed between two questions

- **WHEN** the terminal is closed right after an answer, before the next question is open
- **THEN** the command ends with the exit code of a stopped run, whether or not the signal about it arrives, and nothing was created

#### Scenario: Terminal closed without a signal

- **WHEN** the terminal is closed at a question, and the process that started the command keeps the signal about it to itself
- **THEN** the command ends as well

#### Scenario: Told to end in the middle of a key

- **WHEN** the command got only the beginning of what a key sends, and is told to end
- **THEN** it ends, and the terminal is in its normal mode

#### Scenario: Terminal closed while writing

- **WHEN** the terminal is closed while files are written
- **THEN** a new project is absent or complete, an existing one is as it was or up to date, and no staging directory is left
