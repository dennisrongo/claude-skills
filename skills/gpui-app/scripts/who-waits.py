"""Shows where every thread of a stuck Windows program waits, and which thread holds the lock it waits for.

    python who-waits.py <process id> [folder with the .pdb]

Only for a program of your own: it is stopped for a moment, thread by thread, and goes on afterwards. 64-bit only.
Without symbols a system function shows the name of the nearest one that is exported, so read those names as "somewhere in
this file". Locks that are no CRITICAL_SECTION (SRW locks, Rust's Mutex) don't tell who holds them.
"""
import ctypes as C
import struct
import sys
from ctypes import wintypes as W

U64, PTR = C.c_uint64, C.c_void_p


class Thread(C.Structure):
    _fields_ = [("size", W.DWORD), ("usage", W.DWORD), ("id", W.DWORD), ("process", W.DWORD), ("base", C.c_long), ("delta", C.c_long), ("flags", W.DWORD)]


class Address(C.Structure):
    _fields_ = [("offset", U64), ("segment", W.WORD), ("mode", C.c_int)]


class Frame(C.Structure):
    _fields_ = [("pc", Address), ("back", Address), ("frame", Address), ("stack", Address), ("store", Address), ("table", PTR),
                ("params", U64 * 4), ("far", W.BOOL), ("virtual", W.BOOL), ("reserved", U64 * 3), ("help", C.c_byte * 256)]


class Symbol(C.Structure):
    _fields_ = [("size", W.ULONG), ("type", W.ULONG), ("reserved", U64 * 2), ("index", W.ULONG), ("length", W.ULONG), ("module", U64),
                ("flags", W.ULONG), ("value", U64), ("address", U64), ("register", W.ULONG), ("scope", W.ULONG), ("tag", W.ULONG),
                ("name_length", W.ULONG), ("most", W.ULONG), ("name", C.c_char * 2000)]


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    pid = int(sys.argv[1])
    kernel, debug, psapi = (C.WinDLL(n, use_last_error=True) for n in ("kernel32", "dbghelp", "psapi"))
    for made in (kernel.OpenProcess, kernel.OpenThread, kernel.CreateToolhelp32Snapshot, debug.SymFunctionTableAccess64):
        made.restype = PTR
    debug.SymGetModuleBase64.restype = U64
    debug.StackWalk64.argtypes = [W.DWORD, PTR, PTR, C.POINTER(Frame), PTR, PTR, PTR, PTR, PTR]
    kernel.GetThreadDescription.argtypes = [PTR, C.POINTER(C.c_wchar_p)]
    process = PTR(kernel.OpenProcess(0x0410, False, pid))  # To ask and to read.
    if not process.value:
        sys.exit(f"process {pid} can't be opened: {C.WinError(C.get_last_error())}")
    debug.SymSetOptions(0x2 | 0x4 | 0x10)
    debug.SymInitialize(process, sys.argv[2].encode() if len(sys.argv) > 2 else None, True)

    snapshot, thread, ids = PTR(kernel.CreateToolhelp32Snapshot(4, 0)), Thread(), []
    thread.size = C.sizeof(thread)
    more = kernel.Thread32First(snapshot, C.byref(thread))
    while more:
        if thread.process == pid:
            ids.append(thread.id)
        more = kernel.Thread32Next(snapshot, C.byref(thread))

    def read(at, count):
        to, got = C.create_string_buffer(count), C.c_size_t()
        return to.raw if kernel.ReadProcessMemory(process, U64(at), to, C.c_size_t(count), C.byref(got)) else None

    def locks(stack):
        """The critical sections that the top of the stack points to, with their owners."""
        found = {}
        for (at,) in struct.iter_unpack("<Q", read(stack, 0x300) or b""):
            lock = read(at, 40) if 0x10000 < at < 1 << 47 else None
            if lock:
                _, count, depth, owner, _, _ = struct.unpack("<QiiQQQ", lock)
                if owner in ids and 0 < depth < 20 and count < -1:
                    found[at] = owner
        return found

    def name(at):
        base, module = debug.SymGetModuleBase64(process, U64(at)), C.create_unicode_buffer(300)
        psapi.GetModuleBaseNameW(process, U64(base), module, 300)
        symbol, off = Symbol(size=88, most=1999), U64()
        known = debug.SymFromAddr(process, U64(at), C.byref(off), C.byref(symbol))
        return f"{module.value or '?'}!{symbol.name.decode(errors='replace') if known else hex(at)}"[:180]

    for id in ids:
        handle, title = PTR(kernel.OpenThread(0x004A, False, id)), C.c_wchar_p()  # To stop, to read its registers, to ask.
        if not handle.value:
            continue
        kernel.GetThreadDescription(PTR(kernel.OpenThread(0x0800, False, id)), C.byref(title))
        kernel.SuspendThread(handle)
        try:
            room = C.create_string_buffer(1232 + 16)
            context = (C.addressof(room) + 15) & ~15
            C.c_uint32.from_address(context + 0x30).value = 0x10000B
            kernel.GetThreadContext(handle, PTR(context))
            register = lambda at: U64.from_address(context + at).value
            stack, frame, calls = register(0x98), Frame(), []
            frame.pc.offset, frame.frame.offset, frame.stack.offset = register(0xF8), register(0xA0), stack
            frame.pc.mode = frame.frame.mode = frame.stack.mode = 3
            while len(calls) < 60 and debug.StackWalk64(0x8664, process, handle, C.byref(frame), PTR(context), None,
                                                       debug.SymFunctionTableAccess64, debug.SymGetModuleBase64, None) and frame.pc.offset:
                calls.append(frame.pc.offset)
            held = locks(stack)
        finally:
            kernel.ResumeThread(handle)
        print(f"\n== {id} {title.value or ''}")
        for at, owner in held.items():
            print(f"   {'holds' if owner == id else f'waits for {owner}, which holds'} the lock {at:#x}")
        print("\n".join(f"  {name(at)}" for at in calls))


main()
