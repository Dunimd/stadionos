/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

pub type CInt = i32;
pub type CLong = i64;
pub type CVoid = core::ffi::c_void;
pub type SizeT = usize;
pub type SsizeT = isize;
pub type OffT = i64;
pub type ModeT = u32;
pub type PidT = i32;
pub type UidT = u32;
pub type GidT = u32;
pub type IdT = u32;
pub type KeyT = i32;
pub type SocklenT = u32;
pub type CUlong = u64;

use crate::sys::types::{utimbuf, timeval, timezone, linux_dirent64, Stat, Sockaddr, Timespec, sembuf, sigaction};
use crate::sys::types::SigsetT as sigset_t;

// 系统调用号定义
pub mod syscall_numbers {
    use super::CLong;
    
    pub const SYS_READ: CLong = 0;
    pub const SYS_WRITE: CLong = 1;
    pub const SYS_OPEN: CLong = 2;
    pub const SYS_CLOSE: CLong = 3;
    pub const SYS_STAT: CLong = 4;
    pub const SYS_FSTAT: CLong = 5;
    pub const SYS_LSTAT: CLong = 6;
    pub const SYS_POLL: CLong = 7;
    pub const SYS_LSEEK: CLong = 8;
    pub const SYS_MMAP: CLong = 9;
    pub const SYS_MPROTECT: CLong = 10;
    pub const SYS_MUNMAP: CLong = 11;
    pub const SYS_BRK: CLong = 12;
    pub const SYS_RT_SIGACTION: CLong = 13;
    pub const SYS_RT_SIGPROCMASK: CLong = 14;
    pub const SYS_RT_SIGRETURN: CLong = 15;
    pub const SYS_IOCTL: CLong = 16;
    pub const SYS_PREAD64: CLong = 17;
    pub const SYS_PWRITE64: CLong = 18;
    pub const SYS_READV: CLong = 19;
    pub const SYS_WRITEV: CLong = 20;
    pub const SYS_ACCESS: CLong = 21;
    pub const SYS_PIPE: CLong = 22;
    pub const SYS_SELECT: CLong = 23;
    pub const SYS_SCHED_YIELD: CLong = 24;
    pub const SYS_MREMAP: CLong = 25;
    pub const SYS_MSYNC: CLong = 26;
    pub const SYS_MINCORE: CLong = 27;
    pub const SYS_MADVISE: CLong = 28;
    pub const SYS_SHMGET: CLong = 29;
    pub const SYS_SHMAT: CLong = 30;
    pub const SYS_SHMCTL: CLong = 31;
    pub const SYS_DUP: CLong = 32;
    pub const SYS_DUP2: CLong = 33;
    pub const SYS_PAUSE: CLong = 34;
    pub const SYS_NANOSLEEP: CLong = 35;
    pub const SYS_GETITIMER: CLong = 36;
    pub const SYS_ALARM: CLong = 37;
    pub const SYS_SETITIMER: CLong = 38;
    pub const SYS_GETPID: CLong = 39;
    pub const SYS_SENDFILE: CLong = 40;
    pub const SYS_SOCKET: CLong = 41;
    pub const SYS_CONNECT: CLong = 42;
    pub const SYS_ACCEPT: CLong = 43;
    pub const SYS_SENDTO: CLong = 44;
    pub const SYS_RECVFROM: CLong = 45;
    pub const SYS_SENDMSG: CLong = 46;
    pub const SYS_RECVMSG: CLong = 47;
    pub const SYS_SHUTDOWN: CLong = 48;
    pub const SYS_BIND: CLong = 49;
    pub const SYS_LISTEN: CLong = 50;
    pub const SYS_GETSOCKNAME: CLong = 51;
    pub const SYS_GETPEERNAME: CLong = 52;
    pub const SYS_SOCKETPAIR: CLong = 53;
    pub const SYS_SETSOCKOPT: CLong = 54;
    pub const SYS_GETSOCKOPT: CLong = 55;
    pub const SYS_CLONE: CLong = 56;
    pub const SYS_FORK: CLong = 57;
    pub const SYS_VFORK: CLong = 58;
    pub const SYS_EXECVE: CLong = 59;
    pub const SYS_EXIT: CLong = 60;
    pub const SYS_WAIT4: CLong = 61;
    pub const SYS_KILL: CLong = 62;
    pub const SYS_UNAME: CLong = 63;
    pub const SYS_SEMGET: CLong = 64;
    pub const SYS_SEMOP: CLong = 65;
    pub const SYS_SEMCTL: CLong = 66;
    pub const SYS_SHMDT: CLong = 67;
    pub const SYS_MSGGET: CLong = 68;
    pub const SYS_MSGSND: CLong = 69;
    pub const SYS_MSGRCV: CLong = 70;
    pub const SYS_MSGCTL: CLong = 71;
    pub const SYS_FCNTL: CLong = 72;
    pub const SYS_FLOCK: CLong = 73;
    pub const SYS_FSYNC: CLong = 74;
    pub const SYS_FDATASYNC: CLong = 75;
    pub const SYS_TRUNCATE: CLong = 76;
    pub const SYS_FTRUNCATE: CLong = 77;
    pub const SYS_GETDENTS: CLong = 78;
    pub const SYS_GETCWD: CLong = 79;
    pub const SYS_CHDIR: CLong = 80;
    pub const SYS_FCHDIR: CLong = 81;
    pub const SYS_RENAME: CLong = 82;
    pub const SYS_MKDIR: CLong = 83;
    pub const SYS_RMDIR: CLong = 84;
    pub const SYS_CREAT: CLong = 85;
    pub const SYS_LINK: CLong = 86;
    pub const SYS_UNLINK: CLong = 87;
    pub const SYS_SYMLINK: CLong = 88;
    pub const SYS_READLINK: CLong = 89;
    pub const SYS_CHMOD: CLong = 90;
    pub const SYS_FCHMOD: CLong = 91;
    pub const SYS_CHOWN: CLong = 92;
    pub const SYS_FCHOWN: CLong = 93;
    pub const SYS_LCHOWN: CLong = 94;
    pub const SYS_UMASK: CLong = 95;
    pub const SYS_GETTIMEOFDAY: CLong = 96;
    pub const SYS_GETRLIMIT: CLong = 97;
    pub const SYS_GETRUSAGE: CLong = 98;
    pub const SYS_SYSINFO: CLong = 99;
    pub const SYS_TIMES: CLong = 100;
    pub const SYS_PTRACE: CLong = 101;
    pub const SYS_GETUID: CLong = 102;
    pub const SYS_SYSLOG: CLong = 103;
    pub const SYS_GETGID: CLong = 104;
    pub const SYS_SETUID: CLong = 105;
    pub const SYS_SETGID: CLong = 106;
    pub const SYS_GETEUID: CLong = 107;
    pub const SYS_GETEGID: CLong = 108;
    pub const SYS_SETPGID: CLong = 109;
    pub const SYS_GETPPID: CLong = 110;
    pub const SYS_GETPGRP: CLong = 111;
    pub const SYS_SETSID: CLong = 112;
    pub const SYS_SETREUID: CLong = 113;
    pub const SYS_SETREGID: CLong = 114;
    
    // 进程组相关系统调用
    pub const SYS_CREATE_PROCESS_GROUP: CLong = 2000;
    pub const SYS_SET_PROCESS_GROUP: CLong = 2001;
    pub const SYS_SEND_SIGNAL_GROUP: CLong = 2002;
    pub const SYS_CREATE_SESSION: CLong = 2003;
    
    // 设备相关系统调用
    pub const SYS_DEVICE_ID_FROM_PATH: CLong = 200;
    pub const SYS_GET_DEVICE_INFO: CLong = 201;
    pub const SYS_OPEN_DEVICE: CLong = 202;
    pub const SYS_REGISTER_DEVICE_LISTENER: CLong = 203;
    pub const SYS_UNREGISTER_DEVICE_LISTENER: CLong = 204;
    pub const SYS_DEVICE_READ: CLong = 205;
    pub const SYS_DEVICE_WRITE: CLong = 206;
    pub const SYS_DEVICE_IOCTL: CLong = 207;
    pub const SYS_DEVICE_CLOSE: CLong = 208;
    pub const SYS_DEVICE_STATUS: CLong = 209;
    pub const SYS_ENUMERATE_DEVICES: CLong = 210;
    pub const SYS_FREE_DEVICES: CLong = 211;
    pub const SYS_DEVICE_FLUSH: CLong = 212;
    pub const SYS_GETGROUPS: CLong = 115;
    pub const SYS_SETGROUPS: CLong = 116;
    pub const SYS_SETRESUID: CLong = 117;
    pub const SYS_GETRESUID: CLong = 118;
    pub const SYS_SETRESGID: CLong = 119;
    pub const SYS_GETRESGID: CLong = 120;
    pub const SYS_GETPGID: CLong = 121;
    pub const SYS_SETFSUID: CLong = 122;
    pub const SYS_SETFSGID: CLong = 123;
    pub const SYS_GETSID: CLong = 124;
    pub const SYS_CAPGET: CLong = 125;
    pub const SYS_CAPSET: CLong = 126;
    pub const SYS_RT_SIGPENDING: CLong = 127;
    pub const SYS_RT_SIGTIMEDWAIT: CLong = 128;
    pub const SYS_RT_SIGQUEUEINFO: CLong = 129;
    pub const SYS_RT_SIGSUSPEND: CLong = 130;
    pub const SYS_SIGALTSTACK: CLong = 131;
    pub const SYS_UTIME: CLong = 132;
    pub const SYS_MKNOD: CLong = 133;
    pub const SYS_USELF: CLong = 134;
    pub const SYS_PERSONALITY: CLong = 135;
    pub const SYS_USTAT: CLong = 136;
    pub const SYS_STATFS: CLong = 137;
    pub const SYS_FSTATFS: CLong = 138;
    pub const SYS_SYSFS: CLong = 139;
    pub const SYS_GETPRIORITY: CLong = 140;
    pub const SYS_SETPRIORITY: CLong = 141;
    pub const SYS_SCHED_SETPARAM: CLong = 142;
    pub const SYS_SCHED_GETPARAM: CLong = 143;
    pub const SYS_SCHED_SETSCHEDULER: CLong = 144;
    pub const SYS_SCHED_GETSCHEDULER: CLong = 145;
    pub const SYS_SCHED_GET_PRIORITY_MAX: CLong = 146;
    pub const SYS_SCHED_GET_PRIORITY_MIN: CLong = 147;
    pub const SYS_SCHED_RR_GET_INTERVAL: CLong = 148;
    pub const SYS_MLOCK: CLong = 149;
    pub const SYS_MUNLOCK: CLong = 150;
    pub const SYS_MLOCKALL: CLong = 151;
    pub const SYS_MUNLOCKALL: CLong = 152;
    pub const SYS_VHANGUP: CLong = 153;
    pub const SYS_MODIFY_LDT: CLong = 154;
    pub const SYS_PIVOT_ROOT: CLong = 155;
    pub const SYS_SYSCTL: CLong = 156;
pub const SYS_PRCTL: CLong = 157;
pub const SYS_ARCH_PRCTL: CLong = 158;
pub const SYS_ADJTIMEX: CLong = 159;
pub const SYS_SETRLIMIT: CLong = 160;
pub const SYS_CHROOT: CLong = 161;
pub const SYS_SYNC: CLong = 162;
pub const SYS_ACCT: CLong = 163;
pub const SYS_SETTIMEOFDAY: CLong = 164;
pub const SYS_MOUNT: CLong = 165;
pub const SYS_UMOUNT2: CLong = 166;
pub const SYS_SWAPON: CLong = 167;
pub const SYS_SWAPOFF: CLong = 168;
pub const SYS_REBOOT: CLong = 169;
pub const SYS_SETHOSTNAME: CLong = 170;
pub const SYS_SETDOMAINNAME: CLong = 171;
pub const SYS_IOPL: CLong = 172;
    
    // 线程相关系统调用号
    pub const SYS_THREAD_CREATE: CLong = 1000;
pub const SYS_THREAD_DETACH: CLong = 1001;
pub const SYS_THREAD_JOIN: CLong = 1002;
pub const SYS_THREAD_EXIT: CLong = 1003;
pub const SYS_THREAD_CANCEL: CLong = 1004;
pub const SYS_THREAD_SET_PRIORITY: CLong = 1005;
pub const SYS_THREAD_GET_PRIORITY: CLong = 1006;
pub const SYS_THREAD_SET_NAME: CLong = 1007;
    
    // 网络相关系统调用号
    pub const SYS_SEND: CLong = 2000;
pub const SYS_RECV: CLong = 2001;
    pub const SYS_IOPERM: CLong = 173;
pub const SYS_CREATE_MODULE: CLong = 174;
pub const SYS_INIT_MODULE: CLong = 175;
pub const SYS_DELETE_MODULE: CLong = 176;
pub const SYS_GET_KERNEL_SYMS: CLong = 177;
pub const SYS_QUERY_MODULE: CLong = 178;
pub const SYS_QUOTACTL: CLong = 179;
pub const SYS_NFSSERVCTL: CLong = 180;
pub const SYS_GETPMSG: CLong = 181;
pub const SYS_PUTPMSG: CLong = 182;
pub const SYS_AFS_SYSCALL: CLong = 183;
pub const SYS_TUXCALL: CLong = 184;
pub const SYS_SECURITY: CLong = 185;
pub const SYS_GETTID: CLong = 186;
pub const SYS_READAHEAD: CLong = 187;
pub const SYS_SETXATTR: CLong = 188;
pub const SYS_LSETXATTR: CLong = 189;
pub const SYS_FSETXATTR: CLong = 190;
pub const SYS_GETXATTR: CLong = 191;
pub const SYS_LGETXATTR: CLong = 192;
pub const SYS_FGETXATTR: CLong = 193;
pub const SYS_LISTXATTR: CLong = 194;
pub const SYS_LLISTXATTR: CLong = 195;
pub const SYS_FLISTXATTR: CLong = 196;
pub const SYS_REMOVEXATTR: CLong = 197;
pub const SYS_LREMOVEXATTR: CLong = 198;
pub const SYS_FREMOVEXATTR: CLong = 199;
    pub const SYS_TKILL: CLong = 200;
pub const SYS_TIME: CLong = 201;
pub const SYS_FUTEX: CLong = 202;
pub const SYS_SCHED_SETAFFINITY: CLong = 203;
pub const SYS_SCHED_GETAFFINITY: CLong = 204;
pub const SYS_SET_THREAD_AREA: CLong = 205;
pub const SYS_IO_SETUP: CLong = 206;
pub const SYS_IO_DESTROY: CLong = 207;
pub const SYS_IO_GETEVENTS: CLong = 208;
pub const SYS_IO_SUBMIT: CLong = 209;
pub const SYS_IO_CANCEL: CLong = 210;
pub const SYS_GET_THREAD_AREA: CLong = 211;
pub const SYS_LOOKUP_DCOOKIE: CLong = 212;
pub const SYS_EPOLL_CREATE: CLong = 213;
pub const SYS_EPOLL_CTL_OLD: CLong = 214;
pub const SYS_EPOLL_WAIT_OLD: CLong = 215;
pub const SYS_REMAP_FILE_PAGES: CLong = 216;
pub const SYS_GETDENTS64: CLong = 217;
pub const SYS_SET_TID_ADDRESS: CLong = 218;
pub const SYS_RESTART_SYSCALL: CLong = 219;
pub const SYS_SEMTIMEDOP: CLong = 220;
pub const SYS_FADVISE64: CLong = 221;
pub const SYS_TIMER_CREATE: CLong = 222;
pub const SYS_TIMER_SETTIME: CLong = 223;
pub const SYS_TIMER_GETTIME: CLong = 224;
pub const SYS_TIMER_GETOVERRUN: CLong = 225;
pub const SYS_TIMER_DELETE: CLong = 226;
pub const SYS_CLOCK_SETTIME: CLong = 227;
pub const SYS_CLOCK_GETTIME: CLong = 228;
pub const SYS_CLOCK_GETRES: CLong = 229;
pub const SYS_CLOCK_NANOSLEEP: CLong = 230;
pub const SYS_EXIT_GROUP: CLong = 231;
pub const SYS_EPOLL_WAIT: CLong = 232;
pub const SYS_EPOLL_CTL: CLong = 233;
pub const SYS_TGKILL: CLong = 234;
pub const SYS_UTIMES: CLong = 235;
pub const SYS_VSERVER: CLong = 236;
pub const SYS_MBIND: CLong = 237;
pub const SYS_SET_MEMPOLICY: CLong = 238;
pub const SYS_GET_MEMPOLICY: CLong = 239;
    pub const SYS_MQ_OPEN: CLong = 240;
    pub const SYS_MQ_UNLINK: CLong = 241;
    pub const SYS_MQ_TIMEDSEND: CLong = 242;
    pub const SYS_MQ_TIMEDRECEIVE: CLong = 243;
    pub const SYS_MQ_NOTIFY: CLong = 244;
    pub const SYS_MQ_GETSETATTR: CLong = 245;
    pub const SYS_KEXEC_LOAD: CLong = 246;
    pub const SYS_WAITID: CLong = 247;
    pub const SYS_ADD_KEY: CLong = 248;
    pub const SYS_REQUEST_KEY: CLong = 249;
    pub const SYS_KEYCTL: CLong = 250;
    pub const SYS_IOPRIO_SET: CLong = 251;
    pub const SYS_IOPRIO_GET: CLong = 252;
    pub const SYS_INOTIFY_INIT: CLong = 253;
    pub const SYS_INOTIFY_ADD_WATCH: CLong = 254;
    pub const SYS_INOTIFY_RM_WATCH: CLong = 255;
    pub const SYS_MIGRATE_PAGES: CLong = 256;
    pub const SYS_OPENAT: CLong = 257;
    pub const SYS_MKDIRAT: CLong = 258;
    pub const SYS_MKNODAT: CLong = 259;
    pub const SYS_FCHOWNAT: CLong = 260;
    pub const SYS_FUTIMESAT: CLong = 261;
    pub const SYS_NEWFSTATAT: CLong = 262;
    pub const SYS_UNLINKAT: CLong = 263;
    pub const SYS_RENAMEAT: CLong = 264;
    pub const SYS_LINKAT: CLong = 265;
    pub const SYS_SYMLINKAT: CLong = 266;
    pub const SYS_READLINKAT: CLong = 267;
    pub const SYS_FCHMODAT: CLong = 268;
    pub const SYS_FACCESSAT: CLong = 269;
    pub const SYS_PSELECT6: CLong = 270;
    pub const SYS_PPOLL: CLong = 271;
    pub const SYS_UNSHARE: CLong = 272;
    pub const SYS_SET_ROBUST_LIST: CLong = 273;
    pub const SYS_GET_ROBUST_LIST: CLong = 274;
    pub const SYS_SPLICE: CLong = 275;
    pub const SYS_TEE: CLong = 276;
    pub const SYS_SYNC_FILE_RANGE: CLong = 277;
    pub const SYS_VMSPLICE: CLong = 278;
    pub const SYS_MOVE_PAGES: CLong = 279;
    pub const SYS_UTIMENSAT: CLong = 280;
    pub const SYS_EPOLL_PWAIT: CLong = 281;
    pub const SYS_SIGNALFD: CLong = 282;
    pub const SYS_TIMERFD_CREATE: CLong = 283;
    pub const SYS_EVENTFD: CLong = 284;
    pub const SYS_FALLOCATE: CLong = 285;
    pub const SYS_TIMERFD_SETTIME: CLong = 286;
    pub const SYS_TIMERFD_GETTIME: CLong = 287;
    pub const SYS_ACCEPT4: CLong = 288;
    pub const SYS_SIGNALFD4: CLong = 289;
    pub const SYS_EVENTFD2: CLong = 290;
    pub const SYS_EPOLL_CREATE1: CLong = 291;
    pub const SYS_DUP3: CLong = 292;
    pub const SYS_PIPE2: CLong = 293;
    pub const SYS_INOTIFY_INIT1: CLong = 294;
    pub const SYS_PREADV: CLong = 295;
    pub const SYS_PWRITEV: CLong = 296;
    pub const SYS_RTTGSIGQUEUEINFO: CLong = 297;
    pub const SYS_PERF_EVENT_OPEN: CLong = 298;
    pub const SYS_RECVMMSG: CLong = 299;
    pub const SYS_FANOTIFY_INIT: CLong = 300;
    pub const SYS_FANOTIFY_MARK: CLong = 301;
    pub const SYS_PRLIMIT64: CLong = 302;
    pub const SYS_NAME_TO_HANDLE_AT: CLong = 303;
    pub const SYS_OPEN_BY_HANDLE_AT: CLong = 304;
    pub const SYS_CLOCK_ADJTIME: CLong = 305;
    pub const SYS_SYNCFS: CLong = 306;
    pub const SYS_SENDMMSG: CLong = 307;
    pub const SYS_SETNS: CLong = 308;
    pub const SYS_GETCPU: CLong = 309;
    pub const SYS_PROCESS_VM_READV: CLong = 310;
    pub const SYS_PROCESS_VM_WRITEV: CLong = 311;
    pub const SYS_KCMP: CLong = 312;
    pub const SYS_FINIT_MODULE: CLong = 313;
    pub const SYS_SCHED_SETATTR: CLong = 314;
    pub const SYS_SCHED_GETATTR: CLong = 315;
    pub const SYS_RENAMEAT2: CLong = 316;
    pub const SYS_SECCOMP: CLong = 317;
    pub const SYS_GETRANDOM: CLong = 318;
    pub const SYS_MEMFD_CREATE: CLong = 319;
    pub const SYS_KEXEC_FILE_LOAD: CLong = 320;
    pub const SYS_BPF: CLong = 321;
    pub const SYS_EXECVEAT: CLong = 322;
    pub const SYS_USERFAULTFD: CLong = 323;
    pub const SYS_MEMBARRIER: CLong = 324;
    pub const SYS_MLOCK2: CLong = 325;
    pub const SYS_COPY_FILE_RANGE: CLong = 326;
    pub const SYS_PREADV2: CLong = 327;
    pub const SYS_PWRITEV2: CLong = 328;
    pub const SYS_PKEY_MPROTECT: CLong = 329;
    pub const SYS_PKEY_ALLOC: CLong = 330;
    pub const SYS_PKEY_FREE: CLong = 331;
    pub const SYS_STATX: CLong = 332;
    pub const SYS_IO_PGETEVENTS: CLong = 333;
    pub const SYS_RSEQ: CLong = 334;
}

// 文件操作
#[inline(always)]
pub unsafe fn sys_read(fd: CInt, buf: *mut u8, count: usize) -> SsizeT {
        syscall3(syscall_numbers::SYS_READ as usize, fd as usize, buf as usize, count) as SsizeT
    }

#[inline(always)]
pub unsafe fn sys_write(fd: CInt, buf: *const u8, count: usize) -> SsizeT {
        syscall3(syscall_numbers::SYS_WRITE as usize, fd as usize, buf as usize, count) as SsizeT
    }

#[inline(always)]
pub unsafe fn sys_open(pathname: *const u8, flags: i32, mode: u32) -> i32 {
        syscall3(syscall_numbers::SYS_OPEN as usize, pathname as usize, flags as usize, mode as usize) as i32
    }

    #[inline(always)]
    pub unsafe fn sys_close(fd: i32) -> i32 {
        syscall1(syscall_numbers::SYS_CLOSE as usize, fd as usize) as i32
    }

    #[inline(always)]
    pub unsafe fn sys_ioctl(fd: i32, request: u64, argp: *mut u8) -> i32 {
        syscall3(syscall_numbers::SYS_IOCTL as usize, fd as usize, request as usize, argp as usize) as i32
    }

// 内存管理
#[inline(always)]
pub unsafe fn sys_mmap(
    addr: *mut CVoid,
    length: usize,
    prot: CInt,
    flags: CInt,
    fd: CInt,
    offset: OffT,
) -> *mut CVoid {
    syscall6(
        syscall_numbers::SYS_MMAP as usize,
        addr as usize,
        length,
        prot as usize,
        flags as usize,
        fd as usize,
        offset as usize,
    ) as *mut CVoid
}

#[inline(always)]
pub unsafe fn sys_munmap(addr: *mut u8, length: usize) -> CInt {
        syscall2(syscall_numbers::SYS_MUNMAP as usize, addr as usize, length) as CInt
    }

#[inline(always)]
pub unsafe fn sys_mprotect(addr: *mut u8, len: usize, prot: CInt) -> CInt {
    syscall3(syscall_numbers::SYS_MPROTECT as usize, addr as usize, len, prot as usize) as CInt
}

// 进程管理
#[inline(always)]
pub unsafe fn sys_exit(status: CInt) -> ! {
    syscall1(syscall_numbers::SYS_EXIT as usize, status as usize);
    loop {}
}

#[inline(always)]
pub unsafe fn sys_getpid() -> i32 {
        syscall0(syscall_numbers::SYS_GETPID as usize) as i32
    }

    #[inline(always)]
    pub unsafe fn sys_getppid() -> i32 {
        syscall0(syscall_numbers::SYS_GETPPID as usize) as i32
    }

    #[inline(always)]
    pub unsafe fn sys_fork() -> i32 {
        syscall0(syscall_numbers::SYS_FORK as usize) as i32
    }

    #[inline(always)]
    pub unsafe fn sys_execve(filename: *const u8, argv: *const *const u8, envp: *const *const u8) -> i32 {
        syscall3(syscall_numbers::SYS_EXECVE as usize, filename as usize, argv as usize, envp as usize) as i32
    }

    #[inline(always)]
    pub unsafe fn sys_waitpid(pid: i32, status: *mut i32, options: i32) -> i32 {
        syscall3(syscall_numbers::SYS_WAIT4 as usize, pid as usize, status as usize, options as usize) as i32
    }

#[inline(always)]
pub unsafe fn sys_thread_create(
    start: extern "C" fn(*mut u8) -> *mut u8,
    param: *mut u8,
    stack_size: usize,
    priority: i32,
    detached: bool,
    handle: *mut i32,
) -> i32 {
    syscall6(
        syscall_numbers::SYS_THREAD_CREATE as usize,
        start as usize,
        param as usize,
        stack_size,
        priority as usize,
        if detached { 1 } else { 0 } as usize,
        handle as usize,
    ) as i32
}

#[inline(always)]
pub unsafe fn sys_thread_detach(thread: CInt) -> CInt {
    syscall1(syscall_numbers::SYS_THREAD_DETACH as usize, thread as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_thread_join(handle: i32, result: *mut *mut u8) -> i32 {
    syscall2(syscall_numbers::SYS_THREAD_JOIN as usize, handle as usize, result as usize) as i32
}

#[inline(always)]
pub unsafe fn sys_thread_cancel(thread: CInt) -> CInt {
    syscall1(syscall_numbers::SYS_THREAD_CANCEL as usize, thread as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_thread_set_priority(thread: CInt, priority: i32) -> CInt {
    syscall2(syscall_numbers::SYS_THREAD_SET_PRIORITY as usize, thread as usize, priority as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_thread_get_priority(thread: CInt, priority: *mut i32) -> CInt {
    syscall2(syscall_numbers::SYS_THREAD_GET_PRIORITY as usize, thread as usize, priority as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_thread_set_name(thread: CInt, name: *const u8) -> CInt {
    syscall2(syscall_numbers::SYS_THREAD_SET_NAME as usize, thread as usize, name as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_kill(pid: PidT, sig: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_KILL as usize, pid as usize, sig as usize) as CInt
}

// 网络相关结构定义
#[repr(C)]
pub struct sockaddr {
    pub sa_family: u16,
    pub sa_data: [i8; 14],
}

#[repr(C)]
pub struct stat {
    pub st_dev: u64,
    pub st_ino: u64,
    pub st_nlink: u64,
    pub st_mode: u32,
    pub st_uid: u32,
    pub st_gid: u32,
    pub st_rdev: u64,
    pub st_size: i64,
    pub st_blksize: i64,
    pub st_blocks: i64,
    pub st_atime: i64,
    pub st_atime_nsec: i64,
    pub st_mtime: i64,
    pub st_mtime_nsec: i64,
    pub st_ctime: i64,
    pub st_ctime_nsec: i64,
}





// 网络操作
#[inline(always)]
pub unsafe fn sys_socket(domain: CInt, socket_type: CInt, protocol: CInt) -> CInt {
    syscall3(syscall_numbers::SYS_SOCKET as usize, domain as usize, socket_type as usize, protocol as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_connect(sockfd: CInt, addr: *const Sockaddr, addrlen: SocklenT) -> CInt {
    syscall3(syscall_numbers::SYS_CONNECT as usize, sockfd as usize, addr as usize, addrlen as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_bind(sockfd: CInt, addr: *const sockaddr, addrlen: SocklenT) -> CInt {
    syscall3(
        syscall_numbers::SYS_BIND as usize,
        sockfd as usize,
        addr as usize,
        addrlen as usize,
    ) as CInt
}

#[inline(always)]
pub unsafe fn sys_listen(sockfd: CInt, backlog: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_LISTEN as usize, sockfd as usize, backlog as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_accept(sockfd: CInt, addr: *mut sockaddr, addrlen: *mut SocklenT) -> CInt {
    syscall3(
        syscall_numbers::SYS_ACCEPT as usize,
        sockfd as usize,
        addr as usize,
        addrlen as usize,
    ) as CInt
}

#[inline(always)]
pub unsafe fn sys_send(sockfd: CInt, buf: *const u8, len: usize, flags: CInt) -> SsizeT {
    syscall4(syscall_numbers::SYS_SEND as usize, sockfd as usize, buf as usize, len, flags as usize) as SsizeT
}

#[inline(always)]
pub unsafe fn sys_recv(sockfd: CInt, buf: *mut u8, len: usize, flags: CInt) -> SsizeT {
    syscall4(syscall_numbers::SYS_RECV as usize, sockfd as usize, buf as usize, len, flags as usize) as SsizeT
}

// 文件系统
#[inline(always)]
pub unsafe fn sys_stat(path: *const u8, statbuf: *mut Stat) -> CInt {
    syscall2(syscall_numbers::SYS_STAT as usize, path as usize, statbuf as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_lseek(fd: CInt, offset: OffT, whence: CInt) -> OffT {
    syscall3(syscall_numbers::SYS_LSEEK as usize, fd as usize, offset as usize, whence as usize) as OffT
}

#[inline(always)]
pub unsafe fn sys_ftruncate(fd: CInt, length: OffT) -> CInt {
    syscall2(syscall_numbers::SYS_FTRUNCATE as usize, fd as usize, length as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_fsync(fd: CInt) -> CInt {
    syscall1(syscall_numbers::SYS_FSYNC as usize, fd as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_fstat(fd: CInt, statbuf: *mut Stat) -> CInt {
    syscall2(syscall_numbers::SYS_FSTAT as usize, fd as usize, statbuf as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_lstat(pathname: *const u8, statbuf: *mut Stat) -> CInt {
    syscall2(syscall_numbers::SYS_LSTAT as usize, pathname as usize, statbuf as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_chdir(path: *const u8) -> CInt {
    syscall1(syscall_numbers::SYS_CHDIR as usize, path as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_getcwd(buf: *mut u8, size: usize) -> *mut u8 {
    syscall2(syscall_numbers::SYS_GETCWD as usize, buf as usize, size) as *mut u8
}

#[inline(always)]
pub unsafe fn sys_mkdir(pathname: *const u8, mode: ModeT) -> CInt {
    syscall2(syscall_numbers::SYS_MKDIR as usize, pathname as usize, mode as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rmdir(pathname: *const u8) -> CInt {
    syscall1(syscall_numbers::SYS_RMDIR as usize, pathname as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_unlink(pathname: *const u8) -> CInt {
    syscall1(syscall_numbers::SYS_UNLINK as usize, pathname as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rename(oldpath: *const u8, newpath: *const u8) -> CInt {
    syscall2(syscall_numbers::SYS_RENAME as usize, oldpath as usize, newpath as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_chmod(pathname: *const u8, mode: ModeT) -> CInt {
    syscall2(syscall_numbers::SYS_CHMOD as usize, pathname as usize, mode as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_fchmod(fd: CInt, mode: ModeT) -> CInt {
    syscall2(syscall_numbers::SYS_FCHMOD as usize, fd as usize, mode as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_dup(oldfd: CInt) -> CInt {
    syscall1(syscall_numbers::SYS_DUP as usize, oldfd as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_dup2(oldfd: CInt, newfd: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_DUP2 as usize, oldfd as usize, newfd as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_isatty(fd: CInt) -> CInt {
    syscall1(syscall_numbers::SYS_IOCTL as usize, fd as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_access(pathname: *const u8, mode: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_ACCESS as usize, pathname as usize, mode as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_link(oldpath: *const u8, newpath: *const u8) -> CInt {
    syscall2(syscall_numbers::SYS_LINK as usize, oldpath as usize, newpath as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_symlink(target: *const u8, linkpath: *const u8) -> CInt {
    syscall2(syscall_numbers::SYS_SYMLINK as usize, target as usize, linkpath as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_chown(pathname: *const u8, owner: UidT, group: GidT) -> CInt {
    syscall3(syscall_numbers::SYS_CHOWN as usize, pathname as usize, owner as usize, group as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_utime(pathname: *const u8, times: *const utimbuf) -> CInt {
    syscall2(syscall_numbers::SYS_UTIME as usize, pathname as usize, times as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_getdents64(fd: CInt, dirp: *mut linux_dirent64, count: usize) -> CInt {
    syscall3(syscall_numbers::SYS_GETDENTS64 as usize, fd as usize, dirp as usize, count) as CInt
}

#[inline(always)]
pub unsafe fn sys_readlink(pathname: *const u8, buf: *mut u8, bufsiz: usize) -> SsizeT {
    syscall3(syscall_numbers::SYS_READLINK as usize, pathname as usize, buf as usize, bufsiz) as SsizeT
}

// 时间和定时器
#[inline(always)]
pub unsafe fn sys_gettimeofday(tv: *mut timeval, tz: *mut timezone) -> CInt {
    syscall2(syscall_numbers::SYS_GETTIMEOFDAY as usize, tv as usize, tz as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_clock_gettime(clock_id: CInt, tp: *mut CVoid) -> CInt {
    syscall2(syscall_numbers::SYS_CLOCK_GETTIME as usize, clock_id as usize, tp as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_nanosleep(req: *const Timespec, rem: *mut Timespec) -> CInt {
    syscall2(syscall_numbers::SYS_NANOSLEEP as usize, req as usize, rem as usize) as CInt
}

// 进程管理扩展
pub unsafe fn sys_exit_group(status: CInt) -> ! {
    syscall1(syscall_numbers::SYS_EXIT_GROUP as usize, status as usize);
    loop {}
}
pub unsafe fn sys_setsid() -> CInt {
    syscall0(syscall_numbers::SYS_SETSID as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_setpriority(which: CInt, who: IdT, prio: CInt) -> CInt {
    syscall3(syscall_numbers::SYS_SETPRIORITY as usize, which as usize, who as usize, prio as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_getpriority(which: CInt, who: IdT) -> CInt {
    syscall2(syscall_numbers::SYS_GETPRIORITY as usize, which as usize, who as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_pipe(pipefd: *mut CInt) -> CInt {
    syscall1(syscall_numbers::SYS_PIPE as usize, pipefd as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_shmget(key: KeyT, size: usize, shmflg: CInt) -> CInt {
    syscall3(syscall_numbers::SYS_SHMGET as usize, key as usize, size, shmflg as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_msgget(key: KeyT, msgflg: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_MSGGET as usize, key as usize, msgflg as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_semget(key: KeyT, nsems: CInt, semflg: CInt) -> CInt {
    syscall3(syscall_numbers::SYS_SEMGET as usize, key as usize, nsems as usize, semflg as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_semop(semid: CInt, sops: *const sembuf, nsops: usize) -> CInt {
    syscall3(syscall_numbers::SYS_SEMOP as usize, semid as usize, sops as usize, nsops) as CInt
}

#[inline(always)]
pub unsafe fn sys_wait4(pid: PidT, status: *mut CInt, options: CInt) -> PidT {
    syscall3(syscall_numbers::SYS_WAIT4 as usize, pid as usize, status as usize, options as usize) as PidT
}

#[inline(always)]
pub unsafe fn sys_shmat(shmid: CInt, shmaddr: *const CVoid, shmflg: CInt) -> *mut CVoid {
    syscall3(syscall_numbers::SYS_SHMAT as usize, shmid as usize, shmaddr as usize, shmflg as usize) as *mut CVoid
}

#[inline(always)]
pub unsafe fn sys_shmdt(shmaddr: *const CVoid) -> CInt {
    syscall1(syscall_numbers::SYS_SHMDT as usize, shmaddr as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_shmctl(shmid: CInt, cmd: CInt, buf: *mut CVoid) -> CInt {
    syscall3(syscall_numbers::SYS_SHMCTL as usize, shmid as usize, cmd as usize, buf as usize) as CInt
}

// 信号处理相关系统调用
#[inline(always)]
pub unsafe fn sys_sigsuspend(mask: *const sigset_t) -> CInt {
    syscall1(syscall_numbers::SYS_RT_SIGSUSPEND as usize, mask as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_sigpending(set: *mut sigset_t) -> CInt {
    syscall2(syscall_numbers::SYS_RT_SIGPENDING as usize, set as usize, 8) as CInt
}

#[inline(always)]
pub unsafe fn sys_signal(signum: CInt, handler: extern "C" fn(CInt)) -> extern "C" fn(CInt) {
    use CVoid;
    let old_handler = syscall2(syscall_numbers::SYS_RT_SIGACTION as usize, signum as usize, handler as *const CVoid as usize) as *const u8;
    core::mem::transmute(old_handler)
}

#[inline(always)]
pub unsafe fn sys_gettid() -> PidT {
    syscall0(syscall_numbers::SYS_GETTID as usize) as PidT
}



#[inline(always)]
pub unsafe fn sys_sigaction(signum: CInt, act: *const sigaction, oldact: *mut sigaction) -> CInt {
    syscall3(syscall_numbers::SYS_RT_SIGACTION as usize, signum as usize, act as usize, oldact as usize) as CInt
}

#[inline(always)]
pub unsafe fn sigprocmask(how: CInt, set: *const sigset_t, oldset: *mut sigset_t) -> CInt {
    syscall3(syscall_numbers::SYS_RT_SIGPROCMASK as usize, how as usize, set as usize, oldset as usize) as CInt
}

// 线程相关系统调用
#[inline(always)]
pub unsafe fn sys_thread_exit(result: *mut CVoid) -> ! {
    syscall1(syscall_numbers::SYS_EXIT as usize, result as usize);
    core::hint::unreachable_unchecked()
}

#[inline(always)]
pub unsafe fn sys_sched_yield() -> CInt {
    syscall0(syscall_numbers::SYS_SCHED_YIELD as usize) as CInt
}

// TLS相关系统调用
#[inline(always)]
pub unsafe fn sys_tls_create(key: *mut CInt, _destructor: extern "C" fn(*mut CVoid)) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 2, key as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_tls_set(key: CInt, value: *mut CVoid) -> CInt {
    syscall3(syscall_numbers::SYS_PRCTL as usize, 3, key as usize, value as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_tls_get(key: CInt) -> *mut CVoid {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 4, key as usize) as *mut CVoid
}

#[inline(always)]
pub unsafe fn sys_tls_delete(key: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 5, key as usize) as CInt
}

// 互斥锁相关系统调用
#[inline(always)]
pub unsafe fn sys_mutex_create(_recursive: CInt, handle: *mut CInt) -> CInt {
    if handle.is_null() {
        return -1;
    }
    
    // 简化的互斥锁实现
    *handle = 1;
    0
}

#[inline(always)]
pub unsafe fn sys_mutex_lock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 7, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_mutex_trylock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 10, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_mutex_unlock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 8, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_mutex_destroy(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 9, handle as usize) as CInt
}

// 条件变量相关系统调用
#[inline(always)]
pub unsafe fn sys_cond_create(handle: *mut CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 11, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_cond_wait(cond: CInt, mutex: CInt) -> CInt {
    syscall3(syscall_numbers::SYS_PRCTL as usize, 12, cond as usize, mutex as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_cond_timedwait(cond: CInt, mutex: CInt, timeout: *const CVoid) -> CInt {
    syscall4(syscall_numbers::SYS_PRCTL as usize, 13, cond as usize, mutex as usize, timeout as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_cond_signal(cond: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 14, cond as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_cond_broadcast(cond: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 15, cond as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_cond_destroy(cond: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 16, cond as usize) as CInt
}

// 读写锁相关系统调用
#[inline(always)]
pub unsafe fn sys_rwlock_create(handle: *mut CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 17, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rwlock_rdlock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 18, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rwlock_wrlock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 19, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rwlock_tryrdlock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 20, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rwlock_trywrlock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 21, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rwlock_unlock(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 22, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_rwlock_destroy(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 23, handle as usize) as CInt
}

// 信号量相关系统调用
#[inline(always)]
pub unsafe fn sys_sem_create(initial_value: CInt, handle: *mut CInt) -> CInt {
    syscall3(syscall_numbers::SYS_PRCTL as usize, 24, initial_value as usize, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_sem_wait(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 25, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_sem_trywait(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 26, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_sem_timedwait(handle: CInt, timeout: *const CVoid) -> CInt {
    syscall3(syscall_numbers::SYS_PRCTL as usize, 30, handle as usize, timeout as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_sem_post(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 27, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_sem_getvalue(handle: CInt, value: *mut CInt) -> CInt {
    syscall3(syscall_numbers::SYS_PRCTL as usize, 28, handle as usize, value as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_sem_destroy(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 29, handle as usize) as CInt
}

// 屏障相关系统调用
#[inline(always)]
pub unsafe fn sys_barrier_create(count: CInt, handle: *mut CInt) -> CInt {
    syscall3(syscall_numbers::SYS_PRCTL as usize, 31, count as usize, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_barrier_wait(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 32, handle as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_barrier_destroy(handle: CInt) -> CInt {
    syscall2(syscall_numbers::SYS_PRCTL as usize, 33, handle as usize) as CInt
}



// 系统调用辅助函数
#[inline(always)]
pub unsafe fn syscall0(n: usize) -> usize {
    let ret: usize;
    core::arch::asm!(
        "syscall",
        in("rax") n,
        lateout("rax") ret,
        out("rcx") _,
        out("r11") _,
        clobber_abi("C"),
    );
    ret
}

#[inline(always)]
pub unsafe fn syscall1(n: usize, a1: usize) -> usize {
    let ret: usize;
    core::arch::asm!(
        "syscall",
        in("rax") n,
        in("rdi") a1,
        lateout("rax") ret,
        out("rcx") _,
        out("r11") _,
        clobber_abi("C"),
    );
    ret
}

#[inline(always)]
pub unsafe fn syscall2(n: usize, a1: usize, a2: usize) -> usize {
    let ret: usize;
    core::arch::asm!(
        "syscall",
        in("rax") n,
        in("rdi") a1,
        in("rsi") a2,
        lateout("rax") ret,
        out("rcx") _,
        out("r11") _,
        clobber_abi("C"),
    );
    ret
}

#[inline(always)]
pub unsafe fn syscall3(n: usize, a1: usize, a2: usize, a3: usize) -> usize {
    let ret: usize;
    core::arch::asm!(
        "syscall",
        in("rax") n,
        in("rdi") a1,
        in("rsi") a2,
        in("rdx") a3,
        lateout("rax") ret,
        out("rcx") _,
        out("r11") _,
        clobber_abi("C"),
    );
    ret
}

#[inline(always)]
pub unsafe fn syscall4(n: usize, a1: usize, a2: usize, a3: usize, a4: usize) -> usize {
    let ret: usize;
    core::arch::asm!(
        "syscall",
        in("rax") n,
        in("rdi") a1,
        in("rsi") a2,
        in("rdx") a3,
        in("r10") a4,
        lateout("rax") ret,
        out("rcx") _,
        out("r11") _,
        clobber_abi("C"),
    );
    ret
}

#[inline(always)]
pub unsafe fn syscall5(n: usize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize) -> usize {
    let ret: usize;
    core::arch::asm!(
        "syscall",
        in("rax") n,
        in("rdi") a1,
        in("rsi") a2,
        in("rdx") a3,
        in("r10") a4,
        in("r8") a5,
        lateout("rax") ret,
        out("rcx") _,
        out("r11") _,
        clobber_abi("C"),
    );
    ret
}

#[inline(always)]
pub unsafe fn syscall6(n: usize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize, a6: usize) -> usize {
    let ret: usize;
    core::arch::asm!(
        "syscall",
        in("rax") n,
        in("rdi") a1,
        in("rsi") a2,
        in("rdx") a3,
        in("r10") a4,
        in("r8") a5,
        in("r9") a6,
        lateout("rax") ret,
        out("rcx") _,
        out("r11") _,
        clobber_abi("C"),
    );
    ret
}

// Socket相关系统调用
#[inline(always)]
pub unsafe fn sys_setsockopt(sockfd: CInt, level: CInt, optname: CInt, _optval: *const CVoid, optlen: u32) -> CInt {
    syscall5(syscall_numbers::SYS_PRCTL as usize, 41, sockfd as usize, level as usize, optname as usize, optlen as usize) as CInt
}

#[inline(always)]
pub unsafe fn sys_getsockopt(sockfd: CInt, level: CInt, optname: CInt, _optval: *mut CVoid, optlen: *mut u32) -> CInt {
    syscall5(syscall_numbers::SYS_PRCTL as usize, 42, sockfd as usize, level as usize, optname as usize, optlen as usize) as CInt
}

// 用户和组ID相关系统调用
#[inline(always)]
pub unsafe fn sys_getuid() -> u32 {
        syscall0(syscall_numbers::SYS_GETUID as usize) as u32
    }

    #[inline(always)]
    pub unsafe fn sys_geteuid() -> u32 {
        syscall0(syscall_numbers::SYS_GETEUID as usize) as u32
    }

    #[inline(always)]
    pub unsafe fn sys_getgid() -> u32 {
        syscall0(syscall_numbers::SYS_GETGID as usize) as u32
    }

    #[inline(always)]
    pub unsafe fn sys_getegid() -> u32 {
        syscall0(syscall_numbers::SYS_GETEGID as usize) as u32
    }
    
    // 进程组相关系统调用
    #[inline(always)]
    pub unsafe fn sys_create_process_group() -> PidT {
        syscall0(syscall_numbers::SYS_CREATE_PROCESS_GROUP as usize) as PidT
    }
    
    #[inline(always)]
    pub unsafe fn sys_set_process_group(pid: PidT, pgid: PidT) -> CInt {
        syscall2(syscall_numbers::SYS_SET_PROCESS_GROUP as usize, pid as usize, pgid as usize) as CInt
    }
    
    #[inline(always)]
    pub unsafe fn sys_send_signal_group(pgid: PidT, signal: CInt) -> CInt {
        syscall2(syscall_numbers::SYS_SEND_SIGNAL_GROUP as usize, pgid as usize, signal as usize) as CInt
    }
    
    #[inline(always)]
    pub unsafe fn sys_create_session() -> PidT {
        syscall0(syscall_numbers::SYS_CREATE_SESSION as usize) as PidT
    }