# Utility libraries

Technical code without business rules that several parts share, in the
directory of its ecosystem: `libs/utils/ts/<name>/`, `libs/utils/go/<name>/`.

Name each library for what it does, such as `date-format` or `retry`. A
library named `common` or `helpers` collects everything and is owned by nobody.
