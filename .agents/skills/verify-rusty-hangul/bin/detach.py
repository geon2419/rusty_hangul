#!/usr/bin/env python3
"""Double-fork a command into a new session so verification servers survive the launcher."""
from __future__ import annotations

import os
import sys


def main() -> None:
  if len(sys.argv) < 4:
    sys.stderr.write("usage: detach.py <pidfile> <logfile> <cwd> <cmd>...\n")
    sys.exit(2)

  pidfile, logfile, cwd, *cmd = sys.argv[1:]

  if os.fork() > 0:
    os._exit(0)
  os.setsid()
  if os.fork() > 0:
    os._exit(0)

  os.chdir(cwd)
  logfd = os.open(logfile, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o644)
  os.dup2(logfd, 1)
  os.dup2(logfd, 2)
  if logfd > 2:
    os.close(logfd)
  devnull = os.open(os.devnull, os.O_RDONLY)
  os.dup2(devnull, 0)
  if devnull > 2:
    os.close(devnull)

  with open(pidfile, "w", encoding="utf-8") as handle:
    handle.write(str(os.getpid()))
    handle.flush()
    os.fsync(handle.fileno())

  os.execvp(cmd[0], cmd)


if __name__ == "__main__":
  main()
