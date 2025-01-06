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

#ifndef XCURSOR_H
#define XCURSOR_H

#include <stdint.h>

struct xcursor_image {
	uint32_t version; /* version of the image data */
	uint32_t size; /* nominal size for matching */
	uint32_t width; /* actual width */
	uint32_t height; /* actual height */
	uint32_t xhot; /* hot spot x (must be inside image) */
	uint32_t yhot; /* hot spot y (must be inside image) */
	uint32_t delay; /* animation delay to next frame (ms) */
	uint32_t *pixels; /* pointer to pixels */
};

/*
 * Other data structures exposed by the library API
 */
struct xcursor_images {
	int nimage; /* number of images */
	struct xcursor_image **images; /* array of XcursorImage pointers */
	char *name; /* name used to load images */
};

void
xcursor_images_destroy(struct xcursor_images *images);

void
xcursor_load_theme(const char *theme, int size,
		   void (*load_callback)(struct xcursor_images *, void *),
		   void *user_data);
#endif
