# StadionOS LIBS

The C library for StadionOS aims to reduce the reliance on the C standard library. Although the StadionOS project as a whole
is currently still using the C standard library, we will complete this library in the later stage and apply it to the StadionOS project.

### Project Structure

The current structure of the entire project is as follows:
```
.
├── error           (Error handling)
├── fs              (Current file operations)
├── include         (Header files provided by LIBS)
├── lpi             (Configuration files, global operations, and internationalization)
├── Makefile        (LIBS compilation file)
├── malloc          (Memory operations)
├── math            (Math library)
├── process         (Process operations)
├── README_en.md    (Readme file [English])
├── README.md       (Readme file [Chinese])
├── security        (Security)
├── stdio           
├── string          (String operations)
├── test            (Tests for LIBS, which can also be used as examples)
└── time            (Time)
```

### Compilation

First, you need to ensure that **make** and **gcc** are installed on your computer:

**Debian/Ubuntu**
```bash
sudo apt update
sudo apt install make gcc
```
**Red Hat/CentOS**
```bash
sudo yum install make
sudo yum install gcc
```
**Fedora**
```bash
sudo dnf install make
sudo dnf install gcc
```
**Arch Linux**
```bash
sudo pacman -S make
sudo pacman -S gcc
```

It's worth noting that **StadionOS LIBS** is **a C library for StadionOS**and, normally, should only be used on StadionOS. However, if you wish, you can adapt it to any **Linux distribution** and use it to develop your applications.

By default, this **Makefile** should be called and compiled by the compilation tool of the entire project. After compilation, you will get **libsys.a**.

**Note: The files in the 'test' folder will not be compiled by the main Makefile. The '*.c' files in 'test' will be compiled by the 'test/Makefile' to get the executable file 'test'.**


