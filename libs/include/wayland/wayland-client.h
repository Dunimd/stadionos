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

/** \file
 *
 *  \brief Include the client API and protocol C API.
 *
 *  \warning Use of this header file is discouraged. Prefer including
 *  wayland-client-core.h instead, which does not include the
 *  client protocol header and as such only defines the library
 *  API.
 */

#ifndef WAYLAND_CLIENT_H
#define WAYLAND_CLIENT_H

#include "./wayland-client-core.h"
#include "./wayland-client-protocol.h"

#endif
