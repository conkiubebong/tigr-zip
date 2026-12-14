# Platforms

| Target | State |
|---|---|
| Windows x64 | tested |
| Linux x64 (glibc) | tested in WSL Debian |
| Others | no file layer; not tested |

`zip_writer`, `zip_reader`, `zip_safe` and `zip_text` call no operating system function. `zip_file` needs the `zip_sys` layer and calls the OS. Build a program with:

```sh
daomai build app.tg -o app.exe
```

## Selecting the Linux layer

`zip_sys.tg` in the module is the Windows layer (kernel32). The compiler cannot choose code by target, so a Linux program puts a one-line file named `zip_sys.tg` next to its sources. Local files win over installed modules.

```python
from zip_sys_linux import *
```

Then:

```sh
daomai build app.tg --target=linux -o app
```

`tests/select_linux/` in the repository is a working example; the test script passes it with `--path`.

## The layer

Both files export `SYS_NAME` and eight functions. Handles are integers and -1 means failure; data is `list[int]`.

| Function | Purpose |
|---|---|
| `sys_open_read(path)` | open an existing file |
| `sys_create(path)` | create or truncate |
| `sys_size(handle)` | length, -1 on error |
| `sys_read_at(handle, offset, count)` | ranged read |
| `sys_write(handle, data)` | append; `False` on failure |
| `sys_mkdir(path)` | create one folder |
| `sys_is_dir(path)` | is an existing folder |
| `sys_close(handle)` | close |

The Linux layer takes memory from libc `calloc` and `free` instead of `mem.alloc`.
