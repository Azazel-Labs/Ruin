#!/usr/bin/env bash
# Runs a command on one thread each of two processor cores, where a core runs two (hosted runners give a job two
# such cores):
#
#     bench/history/two-cores.sh COMMAND...
#
# A software graphics driver (lavapipe) makes a frame's copies on threads of its own, while the bench is timing the
# next frame. When the system put one of them on the other half of the timed frame's core, and it leaves them there
# for as long as they're busy, frames of a few microseconds took twice as long for a whole round. Kept to a thread of
# each core, the two never share one. Runs the command as it is where it can't tell (not Linux), where a core runs one
# thread, or where there's only one core.
set -euo pipefail

first=()
shared=""
for siblings in $(cat /sys/devices/system/cpu/cpu[0-9]*/topology/thread_siblings_list 2> /dev/null | sort -Vu); do
  thread="${siblings%%[,-]*}"
  if [ "$thread" != "$siblings" ]; then shared=yes; fi
  first+=("$thread")
done
if [ -n "$shared" ] && [ "${#first[@]}" -ge 2 ] && taskset -c "${first[0]},${first[1]}" true 2> /dev/null; then
  exec taskset -c "${first[0]},${first[1]}" "$@"
fi
exec "$@"
