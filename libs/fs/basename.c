#include "../include/fsd.h"

const char* Sbasename(const char* path) {
	const char *base = strrchr(path, '/');
	return base ? base + 1: path;

}
