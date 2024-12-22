/*
 * Copyright (c) 2024 Wenze Wei
 *
 * This file is part of GenesisOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#include "../include/errorr.h"

void Sperror(const char *s) {
    Sprint("%s: ", s);
    Spperror(Sgetr());
}

void Spperror(int err) {
    switch (err) {
        case EPERM:
            Sprint("Operation not permitted");
            break;
        case ENOENT:
            Sprint("No such file or directory");
            break;
        case ESRCH:
            Sprint("No such process");
            break;
        case EINTR:
            Sprint("Interrupted system call");
            break;
        case EIO:
            Sprint("Input/output error");
            break;
        case ENXIO:
            Sprint("No such device or address");
            break;
        case E2BIG:
            Sprint("Argument list too long");
            break;
        case ENOEXEC:
            Sprint("Exec format error");
            break;
        case EBADF:
            Sprint("Bad file descriptor");
            break;
        case ECHILD:
            Sprint("No child processes");
            break;
        case EAGAIN:
            Sprint("Resource temporarily unavailable");
            break;
        case ENOMEM:
            Sprint("Cannot allocate memory");
            break;
        case EACCES:
            Sprint("Permission denied");
            break;
        case EFAULT:
            Sprint("Bad address");
            break;
        case ENOTBLK:
            Sprint("Block device required");
            break;
        case EBUSY:
            Sprint("Device or resource busy");
            break;
        case EEXIST:
            Sprint("File exists");
            break;
        case EXDEV:
            Sprint("Invalid cross-device link");
            break;
        case ENODEV:
            Sprint("No such device");
            break;
        case ENOTDIR:
            Sprint("Not a directory");
            break;
        case EISDIR:
            Sprint("Is a directory");
            break;
        case EINVAL:
            Sprint("Invalid argument");
            break;
        case ENFILE:
            Sprint("Too many open files in system");
            break;
        case EMFILE:
            Sprint("Too many open files");
            break;
        case ETXTBSY:
            Sprint("Text file busy");
            break;
        case EFBIG:
            Sprint("File too large");
            break;
        case ENOSPC:
            Sprint("No space left on device");
            break;
        case ESPIPE:
            Sprint("Illegal seek");
            break;
        case EROFS:
            Sprint("Read-only file system");
            break;
        case EMLINK:
            Sprint("Too many links");
            break;
        case EPIPE:
            Sprint("Broken pipe");
            break;
        case EDOM:
            Sprint("Numerical argument out of domain");
            break;
        case ERANGE:
            Sprint("Numerical result out of range");
            break;
        case EDEADLK:
            Sprint("Resource deadlock avoided");
            break;
        case ENAMETOOLONG:
            Sprint("File name too long");
            break;
        case ENOLCK:
            Sprint("No locks available");
            break;
        case ENOSYS:
            Sprint("Function not implemented");
            break;
        case ENOTEMPTY:
            Sprint("Directory not empty");
            break;
        case ELOOP:
            Sprint("Too many levels of symbolic links");
            break;
        case EWOULDBLOCK:
            Sprint("Operation would block");
            break;
        case ENOMSG:
            Sprint("No message of desired type");
            break;
        case EIDRM:
            Sprint("Identifier removed");
            break;
        case ECHRNG:
            Sprint("Channel number out of range");
            break;
        case EL2NSYNC:
            Sprint("Level 2 not synchronized");
            break;
        case EL3HLT:
            Sprint("Level 3 halted");
            break;
        case EL3RST:
            Sprint("Level 3 reset");
            break;
        case ELNRNG:
            Sprint("Link number out of range");
            break;
        case EUNATCH:
            Sprint("Protocol driver not attached");
            break;
        case ENOCSI:
            Sprint("No CSI structure available");
            break;
        case EL2HLT:
            Sprint("Level 2 halted");
            break;
        case EBADE:
            Sprint("Invalid exchange");
            break;
        case EBADR:
            Sprint("Invalid request descriptor");
            break;
        case EXFULL:
            Sprint("Exchange full");
            break;
        case ENOANO:
            Sprint("No anode");
            break;
        case EBADRQC:
            Sprint("Invalid request code");
            break;
        case EBADSLT:
            Sprint("Invalid slot");
            break;
        case EDEADLOCK:
            Sprint("Resource deadlock avoided");
            break;
        case EBFONT:
            Sprint("Bad font file format");
            break;
        case ENOSTR:
            Sprint("Device not a stream");
            break;
        case ENODATA:
            Sprint("No data available");
            break;
        case ETIME:
            Sprint("Timer expired");
            break;
        case ENOSR:
            Sprint("Out of streams resources");
            break;
        case ENONET:
            Sprint("Machine is not on the network");
            break;
        case ENOPKG:
            Sprint("Package not installed");
            break;
        case EREMOTE:
            Sprint("Object is remote");
            break;
        case ENOLINK:
            Sprint("Link has been severed");
            break;
        case EADV:
            Sprint("Advertise error");
            break;
        case ESRMNT:
            Sprint("Srmount error");
            break;
        case ECOMM:
            Sprint("Communication error on send");
            break;
        case EPROTO:
            Sprint("Protocol error");
            break;
        case EMULTIHOP:
            Sprint("Multihop attempted");
            break;
        case EDOTDOT:
            Sprint("RFS specific error");
            break;
        case EBADMSG:
            Sprint("Bad message");
            break;
        case EOVERFLOW:
            Sprint("Value too large for defined data type");
            break;
        case ENOTUNIQ:
            Sprint("Name not unique on network");
            break;
        case EBADFD:
            Sprint("File descriptor in bad state");
            break;
        case EREMCHG:
            Sprint("Remote address changed");
            break;
        case ELIBACC:
            Sprint("Can not access a needed shared library");
            break;
        case ELIBBAD:
            Sprint("Accessing a corrupted shared library");
            break;
        case ELIBSCN:
            Sprint(".lib section in a.out corrupted");
            break;
        case ELIBMAX:
            Sprint("Attempting to link in too many shared libraries");
            break;
        case ELIBEXEC:
            Sprint("Cannot exec a shared library directly");
            break;
        case EILSEQ:
            Sprint("Invalid or incomplete multibyte or wide character");
            break;
        case ERESTART:
            Sprint("Interrupted system call should be restarted");
            break;
        case ESTRPIPE:
            Sprint("Streams pipe error");
            break;
        case EUSERS:
            Sprint("Too many users");
            break;
        case ENOTSOCK:
            Sprint("Socket operation on non-socket");
            break;
        case EDESTADDRREQ:
            Sprint("Destination address required");
            break;
        case EMSGSIZE:
            Sprint("Message too long");
            break;
        case EPROTOTYPE:
            Sprint("Protocol wrong type for socket");
            break;
        case ENOPROTOOPT:
            Sprint("Protocol not available");
            break;
        case EPROTONOSUPPORT:
            Sprint("Protocol not supported");
            break;
        case ESOCKTNOSUPPORT:
            Sprint("Socket type not supported");
            break;
        case EOPNOTSUPP:
            Sprint("Operation not supported");
            break;
        case EPFNOSUPPORT:
            Sprint("Protocol family not supported");
            break;
        case EAFNOSUPPORT:
            Sprint("Address family not supported by protocol");
            break;
        case EADDRINUSE:
            Sprint("Address already in use");
            break;
        case EADDRNOTAVAIL:
            Sprint("Cannot assign requested address");
            break;
        case ENETDOWN:
            Sprint("Network is down");
            break;
        case ENETUNREACH:
            Sprint("Network is unreachable");
            break;
        case ENETRESET:
            Sprint("Network dropped connection on reset");
            break;
        case ECONNABORTED:
            Sprint("Software caused connection abort");
            break;
        case ECONNRESET:
            Sprint("Connection reset by peer");
            break;
        case ENOBUFS:
            Sprint("No buffer space available");
            break;
        case EISCONN:
            Sprint("Transport endpoint is already connected");
            break;
        case ENOTCONN:
            Sprint("Transport endpoint is not connected");
            break;
        case ESHUTDOWN:
            Sprint("Cannot send after transport endpoint shutdown");
            break;
        case ETOOMANYREFS:
            Sprint("Too many references: cannot splice");
            break;
        case ETIMEDOUT:
            Sprint("Connection timed out");
            break;
        case ECONNREFUSED:
            Sprint("Connection refused");
            break;
        case EHOSTDOWN:
            Sprint("Host is down");
            break;
        case EHOSTUNREACH:
            Sprint("No route to host");
            break;
        case EALREADY:
            Sprint("Operation already in progress");
            break;
        case EINPROGRESS:
            Sprint("Operation now in progress");
            break;
        case ESTALE:
            Sprint("Stale file handle");
            break;
        case EUCLEAN:
            Sprint("Structure needs cleaning");
            break;
        case ENOTNAM:
            Sprint("Not a XENIX named type file");
            break;
        case ENAVAIL:
            Sprint("No XENIX semaphores available");
            break;
        case EISNAM:
            Sprint("Is a named type file");
            break;
        case EREMOTEIO:
            Sprint("Remote I/O error");
            break;
        case EDQUOT:
            Sprint("Disk quota exceeded");
            break;
        case ENOMEDIUM:
            Sprint("No medium found");
            break;
        case EMEDIUMTYPE:
            Sprint("Wrong medium type");
            break;
        case ECANCELED:
            Sprint("Operation canceled");
            break;
        case ENOKEY:
            Sprint("Required key not available");
            break;
        case EKEYEXPIRED:
            Sprint("Key has expired");
            break;
        case EKEYREVOKED:
            Sprint("Key has been revoked");
            break;
        case EKEYREJECTED:
            Sprint("Key was rejected by service");
            break;
        case EOWNERDEAD:
            Sprint("Owner died");
            break;
        case ENOTRECOVERABLE:
            Sprint("State not recoverable");
            break;
        case RETAIN1:
            Sprint("Retain error");
            break;
        case RETAIN2:
            Sprint("Retain error");
            break;
        case RETAIN3:
            Sprint("Retain error");
            break;
        case RETAIN4:
            Sprint("Retain error");
            break;
        default:
            Sprint("Unknown error");
            break;
       }
}