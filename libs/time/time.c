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

#include "../include/time.h"

/**
 * @brief Get the current time.
 *
 * @param timer Pointer to a time_t variable to store the current time.
 * @return The current time in seconds since the Epoch.
 */
time_t Stime(time_t *timer) {
    struct timeval tv;
    gettimeofday(&tv, NULL);
    if (timer)
        *timer = tv.tv_sec;

    return tv.tv_sec;
}
