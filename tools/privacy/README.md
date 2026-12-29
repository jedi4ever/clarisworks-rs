# Privacy audit

`audit.py` checks that nothing from the private document set (file copies, text,
file or folder names) has reached the repository, in any commit of any branch. It runs
on the machine that holds the private set and prints counts and repository locations
only. Usage is in the script's docstring.

A clean run looks like: no `PRIVATE FILE COPY`, no `ClarisWorks-like file`, and
`text-windows=0` everywhere. `name-stems` and `folder-words` hits are often ordinary
words that happen to be a file name (for example "characters" or "history"); look each one
up in the repository (not in the private set) and reword it if it describes a private
document.
