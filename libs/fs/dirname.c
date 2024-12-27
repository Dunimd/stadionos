#include "../include/fsd.h"

char* Sdirname(const char* path) {

	char *dir = strdup(path);
	char *base = strrchr(dir, '/');

	if (base) {
		*base = '\0';
	}
	else {
		Sfree(dir);
		return NULL;
	}
	return dir;

}
