#!/usr/bin/python3
"""Mirror the X11 Caps Lock state into the tmux user option @capslock.

Started by tmux.conf with run-shell -b. Sleeps until X reports an indicator
change; setting the option makes tmux redraw the status bar immediately.
Always exits 0 and prints nothing, as tmux would show either in the pane.
"""
import ctypes
import os
import select
import signal
import socket
import subprocess
import sys
import time

PR_SET_PDEATHSIG = 1
XKB_USE_CORE_KBD = 0x100
XKB_INDICATOR_STATE_MASK = 1 << 4


def tmux(*args):
    subprocess.call(["tmux", *args], stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL)


def take_over(address, timeout=3):
    """Bind address, asking any helper already holding it to exit.

    Connecting is the request. The old helper is not killed because tmux
    reports a background job that dies from a signal in the active pane.
    """
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        lock = socket.socket(socket.AF_UNIX)
        try:
            lock.bind(address)
            lock.listen(1)
            return lock
        except OSError:
            pass
        try:
            lock.connect(address)
        except OSError:
            pass
        lock.close()
        time.sleep(0.05)
    return None


def use_server_display():
    """Use the X display the tmux server was started on.

    run-shell passes on the current session's environment, which after an SSH
    attach names a forwarded display (or none), not this machine's keyboard.
    """
    for name in ("DISPLAY", "XAUTHORITY"):
        out = subprocess.run(["tmux", "show-environment", "-g", name],
                             stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                             universal_newlines=True).stdout.strip()
        if out.startswith(name + "="):
            os.environ[name] = out.split("=", 1)[1]
        else:
            os.environ.pop(name, None)


def x_connection_lost(_display):
    tmux("set", "-gu", "@capslock")
    os._exit(0)


def main():
    # Do not outlive the tmux server, even if it is killed outright.
    ctypes.CDLL(None).prctl(PR_SET_PDEATHSIG, signal.SIGTERM)

    # One helper per tmux server: reloading the config replaces the old one.
    # An abstract socket disappears with the process, so it cannot go stale.
    server_pid = os.environ["TMUX"].split(",")[1]
    lock = take_over("\0tmux-capslock-" + server_pid)
    if lock is None:
        return

    use_server_display()
    x11 = ctypes.CDLL("libX11.so.6")
    x11.XOpenDisplay.restype = ctypes.c_void_p
    x11.XInternAtom.restype = ctypes.c_ulong
    display = ctypes.c_void_p(x11.XOpenDisplay(None))
    if not display:
        tmux("set", "-gu", "@capslock")
        return

    handler = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_void_p)(x_connection_lost)
    x11.XSetIOErrorHandler(handler)

    if not x11.XkbQueryExtension(display, None, None, None, None, None):
        return
    caps = ctypes.c_ulong(x11.XInternAtom(display, b"Caps Lock", 0))
    x11.XkbSelectEvents(display, XKB_USE_CORE_KBD, XKB_INDICATOR_STATE_MASK,
                        XKB_INDICATOR_STATE_MASK)

    x_fd = x11.XConnectionNumber(display)
    event = ctypes.create_string_buffer(256)  # larger than any XEvent
    state = ctypes.c_int()
    shown = None
    while True:
        x11.XkbGetNamedIndicator(display, caps, None, ctypes.byref(state),
                                 None, None)
        if state.value != shown:
            shown = state.value
            tmux("set", "-g", "@capslock", str(shown))
        while not x11.XPending(display):
            ready, _, _ = select.select([x_fd, lock], [], [])
            if lock in ready:
                os._exit(0)  # a newer helper is taking over
        x11.XNextEvent(display, event)


try:
    main()
except Exception:
    pass
sys.exit(0)
