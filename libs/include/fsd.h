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

#ifndef LIBS_FSD_H
#define LIBS_FSD_H

#include <stdint.h>
#include <fcntl.h>
#include <unistd.h>
#include <sys/types.h>
#include <sys/mman.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <pthread.h>
#include <stdatomic.h>
#include <sys/stat.h>
#include <linux/wait.h>

<<<<<<< HEAD
#ifdef __x86_64__
	#define SYS_mmap SYS_mmap
#else 
	#define SYS_mmap SYS_mmap2
#endif

typedef struct
{
	short 		level;
	unsigned 	flags;
	char 		fd;
	unsigned char 	hold;
	short 		bsize;
	unsigned char 	*buffer;
	unsigned char 	*curp;
	unsigned 	istemp;
	short 		token;
}TFILE;
=======
#define MAX_FD             1024
#define MAX_INODES         256
#define MAX_FILENAME_LEN   256
#define MAXQUOTAS          8
>>>>>>> a98a72c (2024.12.27)

typedef unsigned long kdev_t;

struct Tinode;
struct Tfile;
struct Tblock_device;
struct Tpage;
struct Tdquot;
struct Tpipe_inode_info;
struct Tlinux_dirent;
struct Tlist_head;
struct Thlist_node;

struct Tdentry {
    const char    *name;
    struct Tinode *inode;
};

typedef struct {
    short          level;
    unsigned       flags;
    char           fd;
    unsigned char  hold;
    short          bsize;
    unsigned char *buffer;
    unsigned char *curp;
    unsigned int   istemp;
    short          token;
} TFILE;

typedef struct {
    int  fd;
    char buf[1024];
    int  pos;
} TDIR;

struct Tlinux_dirent {
    uint64_t       d_ino;
    uint64_t       d_offset;
    unsigned short d_reclen;
    char           d_name[];
};

struct Tlist_head {
    struct Tlist_head *next, *prev;
};

struct Thlist_node {
    struct Thlist_node *next;
    struct Thlist_node **pprev;
};

struct Tattr {
    unsigned long   size;
    uid_t           uid;
    gid_t           gid;
    umode_t         mode;
    struct timespec atime;
    struct timespec mtime;
};

struct Tfile_operations {
    struct Tinode *(*open)(struct Tinode *inode);
    void          (*release)(struct Tinode *inode);
    ssize_t       (*read)(struct Tfile *filp, char __user *buf,
                          size_t count, loff_t *pos);
    ssize_t       (*write)(struct Tfile *filp, const char __user *buf,
                           size_t count, loff_t *pos);
    int           (*ioctl)(struct Tfile *filp, unsigned int cmd,
                           unsigned long arg);
    loff_t        (*llseek)(struct Tfile *filp, loff_t offset, int whence);
};

struct Tinode_operations {
    int  (*create)(struct Tinode *dir, const char *name, umode_t mode);
    struct Tinode *(*lookup)(struct Tinode *dir, const char *name);
    int  (*link)(struct Tinode *old_inode, struct Tinode *dir, const char *name);
    int  (*unlink)(struct Tinode *dir, const char *name);
    int  (*mkdir)(struct Tinode *dir, const char *name, umode_t mode);
    int  (*rmdir)(struct Tinode *dir, const char *name);
    int  (*rename)(struct Tinode *old_dir, const char *old_name,
                   struct Tinode *new_dir, const char *new_name);
    int  (*setattr)(struct Tinode *inode, const struct Tattr *attr);
};

struct Tsuper_block {
    unsigned long                s_blocksize;
    unsigned long                s_maxbytes;
    unsigned long                s_free_inodes;
    unsigned long                s_free_blocks;
    unsigned long                s_dirty;
    const struct Tfile_operations *s_op;
    struct Tinode               *s_root;
    char                         s_uuid[16];
};

struct Tfile_lock {
    struct Tfile    *fl_file;
    struct Tinode   *fl_inode;
    loff_t          fl_start;
    loff_t          fl_end;
    unsigned char   fl_type;
    unsigned int    fl_pid;
    struct Tfile_lock *fl_next;
};

struct Taddress_space {
    struct Tinode          *host;
    void                  *private_data;
    struct Tblock_device   *bdev;
    struct Tpage           *page_cache;
    struct Tlist_head      page_list;
    struct mutex           lock;
    struct wait_queue_head_t read_queue;
    struct wait_queue_head_t write_queue;
};

struct Tdquot {
    struct Tinode   *d_inode;
    unsigned int    d_uid;
    unsigned int    d_gid;
    unsigned long   d_bhard;
        unsigned long   d_bsoft;
    unsigned long   d_ihard;
    unsigned long   d_isoft;
    unsigned long   d_flags;
    struct Tdquot  *d_next;
};

struct Tpipe_inode_info {
    struct Tinode  *inode;
    struct Tfile   *readers;
    struct Tfile   *writers;
    struct Tlist_head wait;
    unsigned int   buffers;
    struct mutex   mutex;
    struct wait_queue_head_t read_queue;
    struct wait_queue_head_t write_queue;
    char          *buffer;
};

struct Tinode {
    struct Thlist_node i_hash;            // Hash list node
    struct Tlist_head   i_list;           // List for inodes
    struct Tlist_head   i_dentry;         // Directory entry list
    unsigned long       i_ino;             // Inode number
    atomic_int         i_count;           // Reference count
    umode_t            i_mode;            // File mode
    unsigned int       i_nlink;           // Number of links
    uid_t              i_uid;             // User ID of owner
    gid_t              i_gid;             // Group ID of owner
    kdev_t             i_rdev;            // Device ID (if special file)
    loff_t             i_size;            // Size of the file
    struct timespec    i_atime;           // Last access time
    struct timespec    i_mtime;           // Last modification time
    struct timespec    i_ctime;           // Last status change time
    unsigned int       i_blkbits;         // Block size in bits
    unsigned long      i_blksize;         // Block size in bytes
    unsigned long      i_version;         // Version number
    unsigned long      i_blocks;          // Number of blocks allocated
    unsigned short     i_bytes;           // Number of bytes used
    pthread_spinlock_t i_lock;            // Spinlock for concurrent access
    struct Tinode_operations *i_op;       // Inode operations
    struct Tfile_operations *i_fop;       // File operations
    struct Tsuper_block *i_sb;            // Superblock reference
    struct Tfile_lock *i_flock;           // File lock
    struct Taddress_space *i_mapping;     // Address space
    struct Taddress_space i_data;         // Data address space
    struct Tdquot *i_dquot[MAXQUOTAS];    // Disk quotas
    struct Tlist_head i_devices;          // Device list
    struct Tpipe_inode_info *i_pipe;      // Pipe associated with the inode
    unsigned long    i_dnotify_mask;      // Dnotify mask
    unsigned long    i_state;             // Inode state
    unsigned long    dirtied_when;        // Last dirtied time
    unsigned int     i_flags;             // Inode flags
    unsigned char    i_sock;              // Socket information
    atomic_int       i_writecount;       // Write count
    void             *i_security;         // Security information
    __u32            i_generation;        // Generation number
    union {
        void *generic_ip;                  // Generic IP data
    } u;
};

struct Tinode  inodes[MAX_INODES];
int            inode_count = 0;
struct Tdentry root_directory[MAX_INODES];
int            dentry_count = 0;
struct Tinode *fd_table[MAX_FD];

ssize_t               Sread(int fd, void *buf, size_t count);
ssize_t               Sopen(const char *pathname, int flags, mode_t mode);
ssize_t               Swrite(int fd, const void *buf, size_t count);
int                   Sclose(int fd);
int                   Smkdir(const char *path, mode_t mode);
int                   Srmdir(const char *path);
TDIR                 *Sopendir(const char *name);
struct Tlinux_dirent *Sreaddir(TDIR *dirp);
int                   Sclosedir(TDIR *dirp);

#endif // LIBS_FSD_H