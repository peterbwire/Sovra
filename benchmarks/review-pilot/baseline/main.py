"""Read-only matched fixture, not a port of the complete Task Manager."""
import errno
import re
import sys
from pathlib import Path

LIMIT = 16 * 1024 * 1024


def integer(text):
    if not re.fullmatch(r"-?(0|[1-9][0-9]*)", text):
        raise ValueError()
    value = int(text)
    if not -(2**63) <= value < 2**63:
        raise ValueError()
    return value


def decode(text):
    lines = text.split("\n")
    if len(lines) < 3 or lines[-1] != "" or lines[0] not in ("SVR-TASKS-1", "SVR-TASKS-2"):
        raise ValueError()
    next_id = integer(lines[1])
    if next_id <= 0:
        raise ValueError()
    rows = lines[2:-1]
    legacy = lines[0] == "SVR-TASKS-1"
    if legacy and len(rows) != 3:
        raise ValueError()
    tasks, ids, titles = [], set(), set()
    for row in rows:
        fields = row.split("|", 2)
        if len(fields) != 3:
            raise ValueError()
        id_text, flag, title = fields
        task_id = integer(id_text)
        if task_id < 0 or flag not in ("0", "1"):
            raise ValueError()
        if task_id == 0:
            if not legacy or flag != "0" or title:
                raise ValueError()
            continue
        if task_id >= next_id or not title or "\r" in title:
            raise ValueError()
        if task_id in ids or title in titles:
            raise ValueError()
        ids.add(task_id)
        titles.add(title)
        tasks.append((task_id, flag == "1", title))
    return tasks


def matching_count(tasks, mode, query=""):
    return sum(1 for _, done, title in tasks
               if (mode != "completed" or done) and (mode != "open" or not done)
               and query in title)


def escape(text):
    return "".join(f"\\u{{{ord(c):04X}}}" if ord(c) <= 31 or 127 <= ord(c) <= 159 else c
                   for c in text)


def fail(message):
    print(message)
    return 1


def load(path):
    if not path or "\0" in path:
        raise OSError(errno.EINVAL, "invalid path")
    with open(path, "rb") as stream:
        data = stream.read(LIMIT + 1)
    if len(data) > LIMIT:
        raise OverflowError()
    return decode(data.decode("utf-8"))


def main(args):
    if len(args) != 2:
        return fail("error: expected list <path>")
    command, path = args
    if command != "list":
        return fail("error: unknown command")
    try:
        tasks = load(path)
    except FileNotFoundError:
        tasks = []
    except UnicodeDecodeError:
        return fail("error: load invalid_utf8")
    except ValueError:
        return fail("error: invalid task file")
    except OverflowError:
        return fail("error: load too_large")
    except OSError as exc:
        category = {errno.EACCES: "permission_denied", errno.EPERM: "permission_denied",
                    errno.EINVAL: "invalid_path"}.get(exc.errno, "io")
        return fail("error: load " + category)
    print("tasks:")
    for task_id, done, title in tasks:
        print(f"{task_id} | {'done' if done else 'open'} | {escape(title)}")
    print(f"count {len(tasks)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
