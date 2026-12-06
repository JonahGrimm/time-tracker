const appWindow = window.__TAURI__.window.getCurrentWindow();

document.getElementById("minimize").onclick = () =>
    appWindow.minimize();

document.getElementById("maximize").onclick = () =>
    appWindow.toggleMaximize();

document.getElementById("close").onclick = () =>
    appWindow.close();