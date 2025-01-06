/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of EpochOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

#pragma once

#define HAVE_ACCEPT4

#define HAVE_BROKEN_MSG_CMSG_CLOEXEC 0

#define HAVE_MEMFD_CREATE

#define HAVE_MKOSTEMP

#define HAVE_MREMAP

#define HAVE_POSIX_FALLOCATE

#define HAVE_PRCTL

#define HAVE_STRNDUP

#define HAVE_SYS_PRCTL_H

#undef HAVE_SYS_PROCCTL_H

#undef HAVE_SYS_UCRED_H

#define HAVE_XUCRED_CR_PID 0

#define PACKAGE "wayland"

#define PACKAGE_VERSION "1.23.90"

