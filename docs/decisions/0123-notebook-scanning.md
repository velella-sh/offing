---
title: Read notebooks as their own dependency scope
---

# 0123. Read notebooks as their own dependency scope

**Status** Accepted

The `python` detector reads `.ipynb` files. Cells are never executed. Each notebook is a separate
dependency scope, because a notebook installs into its own session. Imports are usage evidence and
declare nothing: an import name is not a package name, and Colab and Kaggle preinstall many packages.

A notebook finding keeps `location.line` as the line in the file and reuses the optional
`jsonPointer` of decision 0046 for the cell (`/cells/2/source/0`). The summary names the 1-based
cell and line. No schema changes. Text output shows `path:line` when a location has both.
