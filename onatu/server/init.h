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

#ifndef ONATU_SERVER_INIT_H
#define ONATU_SERVER_INIT_H

#include <stdlib.h>
#include <wlr/types/wlr_viewporter.h>

#include "seat.h"
#include "popup.h"
#include "input.h"
#include "output.h"
#include "cursor.h"
#include "toplevel.h"
#include "compositor.h"
#include "decoration.h"

int main(int argc, char *argv[]);

#endif //ONATU_SERVER_INIT_H