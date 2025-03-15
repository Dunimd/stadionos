# StadionOS LIBS

适用于StadionOS的 C 库，将减少对 C 标准库的依赖，虽然目前StadionOS项目的整体仍在使用 C 标准库，但我们将在后期完成该库，并应用于StadionOS项目中去。

### 项目结构

目前整个项目的结构如下
```
.
├── error           (错误处理）
├── fs              (目前关于对文件的操作)
├── include         (LIBS提供的头文件)
├── lpi             (配置文件，全局操作和国际化)
├── Makefile        (LIBS编译文件)
├── malloc          (内存操作)
├── math            (数学库)
├── process         (进程操作)
├── README_en.md    (自述文件[English])
├── README.md       (自述文件[Chinese])
├── security        (安全)
├── stdio           
├── string          (字符串操作)
├── test            (对于LIBS的测试，同样可作为示例)
└── time            (时间)
```

### 编译

首先你得确保您的计算机上已安装 **make** 和 **gcc**：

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

值得注意的是，**StadionOS LIBS** 是**适用于 StadionOS 的 C 库**，正常情况下应该只在 StadionOS 上使用。不过，如果你愿意，你可以将其适配到任何 **Linux 发行版**，并使用它来开发你的应用程序。

默认情况下该**Makefile**应由整个项目的编译工具调用编译，编译后会得到**libsys.a**。

**注意：'test'文件夹下的文件不会被编译，'test'下的'*.c'将由'test/Makefile'编译得到可执行文件'test'。**


