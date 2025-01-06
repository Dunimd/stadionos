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

#include "../include/lpi.h"

/**
 * @brief Reads a configuration value from a file.
 *
 * This function reads a configuration value associated with 'key' from the file specified by 'file'.
 * It uses SXread to perform the operation and returns 0 on success or -1 on error.
 *
 * @param file The path of the configuration file to read from.
 * @param key The key to search for in the configuration file.
 * @param global The buffer to store the read value.
 * @return int 0 on success, or -1 on error.
 */
int Srcof(const char *file, const char *key, char *global) {
    ssize_t readLen = SXread(file, key, global, GLOBAL_BUFFER_SIZE);
    return readLen < 0 ? -1 : 0;
}

/**
 * @brief Writes a configuration value to a file.
 *
 * This function writes a configuration value associated with 'key' to the file specified by 'file'.
 * It uses SXwrite to perform the operation and returns 0 on success or -1 on error.
 *
 * @param file The path of the configuration file to write to.
 * @param key The key to associate with the value in the configuration file.
 * @param value The value to be written to the configuration file.
 * @return int 0 on success, or -1 on error.
 */
int Swcof(const char *file, const char *key, const char *value) {
    if (SXwrite(file, key, value) != 0)
      return -1;

    return 0;
}
