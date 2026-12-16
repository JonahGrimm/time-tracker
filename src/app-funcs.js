
const appWindow = window.__TAURI__.window.getCurrentWindow();
const { open } = window.__TAURI__.dialog;

// Window controls
document.getElementById("minimize").onclick = () =>
    appWindow.minimize();

document.getElementById("maximize").onclick = () =>
    appWindow.toggleMaximize();

document.getElementById("close").onclick = () =>
    appWindow.close();

// File picker
document.getElementById("open-file").onclick = () =>
    openWorkbook();

async function openWorkbook() {
    try {
        const selected = await open({
            multiple: false,
            directory: false,
            filters: [{
                name: 'Excel Workbook',
                extensions: ['xlsx']
            }]
        });

        if (!selected) return;

        console.log("Selected workbook:", selected);

    } catch (error) {
        console.error("Failed to open workbook:", error);
    }
}
