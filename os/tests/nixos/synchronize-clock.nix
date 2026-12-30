# Set the largest error of the kernel clock, as a time server does. Each change of the date sets
# it back to "not synchronized".
{ pkgs }:
pkgs.writeText "synchronize-clock.py" ''
  import ctypes
  class Timex(ctypes.Structure):
      _fields_ = [("modes", ctypes.c_uint), ("offset", ctypes.c_long), ("freq", ctypes.c_long),
                  ("maxerror", ctypes.c_long), ("rest", ctypes.c_long * 32)]
  timex = Timex(modes=4, maxerror=1000)
  assert ctypes.CDLL(None, use_errno=True).adjtimex(ctypes.byref(timex)) >= 0
''
