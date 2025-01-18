#include "../include/DES.h"

int main() {
    TGraphicsServer* server = Sixserver();

    TWindowCreateRequest request = {800, 600, "Test Window"};
    createWindow(server, &request);

    // 启动事件循环
    SeventLoop(server);
}