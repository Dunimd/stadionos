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

pub mod syscall;
pub mod process;
pub mod signal;
pub mod thread;
pub mod time;
pub mod types;
pub mod types_ext;
pub mod utsname;
pub mod error;

pub use types::Timespec;
// 从types_ext导出核心类型
pub use types_ext::{VirtAddr, NanoTime, UserId, GroupId};
// 从types导出其他类型
pub use types::*;
pub use error::ErrorCode;

// 重新导出核心功能
pub use thread::{
    ThreadId,
    ThreadHandle,
    ThreadAttributes,
    ThreadPriority,
    ThreadState,
    Mutex,
    ConditionVariable,
    Semaphore,
    Barrier,
    init_thread_manager,
    create_thread,
    exit_thread,
    sleep,
    yield_thread,
};

// 公共接口导出
pub use process::{ProcessManager, ProcessId, /* ...other items... */}; // Remove Timespec from process::*

// 重新导出系统调用相关接口
pub use syscall::{syscall0, syscall1, syscall2, syscall3, syscall4, syscall5, syscall6, syscall_numbers};