const appWindow = window.__TAURI__.window.getCurrentWindow();
const { open, save } = window.__TAURI__.dialog;
const { invoke } = window.__TAURI__.core;

let workbookPath = null;

// ------------------------------------
// Window controls
// ------------------------------------

document.getElementById("minimize").onclick = () =>
    appWindow.minimize();

document.getElementById("maximize").onclick = () =>
    appWindow.toggleMaximize();

document.getElementById("close").onclick = () =>
    appWindow.close();


// ------------------------------------
// View management
// ------------------------------------

function showEmptyState() {
    document.getElementById("empty-state").hidden = false;
    document.getElementById("workbook-view").hidden = true;
}

function showWorkbookView() {
    document.getElementById("empty-state").hidden = true;
    document.getElementById("workbook-view").hidden = false;
}


// ------------------------------------
// File menu
// ------------------------------------

const fileMenu = document.getElementById("file-dropdown");

document.getElementById("open-file").onclick = (event) => {
    event.stopPropagation();
    fileMenu.classList.toggle("open");
};

document.addEventListener("click", (event) => {
    if (!event.target.closest(".file-menu")) {
        fileMenu.classList.remove("open");
    }
});


// ------------------------------------
// Choose existing workbook
// ------------------------------------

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

        const settings = await invoke(
            'set_workbook_path',
            { path: selected }
        );

        workbookPath = settings.workbook_path;

        showWorkbookView();

    } catch (error) {
        console.error("Failed to open workbook:", error);
    }
}


// ------------------------------------
// Create new workbook
// ------------------------------------

async function createWorkbook() {
    try {
        const selected = await save({
            title: "Create New Timesheet",
            defaultPath: "Timesheet.xlsx",
            filters: [
                {
                    name: "Excel Workbook",
                    extensions: ["xlsx"]
                }
            ]
        });

        // User cancelled.
        if (!selected) return;

        // Ensure the file has an .xlsx extension.
        const path = selected.toLowerCase().endsWith(".xlsx")
            ? selected
            : `${selected}.xlsx`;

        // Create and initialize the workbook in Rust.
        const settings = await invoke("create_workbook", {
            path,
            hourlyRate: 0
        });

        workbookPath = settings.workbook_path;
        showWorkbookView();

    } catch (error) {
        console.error("Failed to create workbook:", error);
    }
}

// ------------------------------------
// Launch selected workbook with associated program
// ------------------------------------

async function launchWorkbook() {
    if (!workbookPath) return;

    try {
        await invoke("open_workbook", {
            path: workbookPath
        });
    } catch (error) {
        console.error("Failed to open timesheet:", error);
    }
}


// ------------------------------------
// Button bindings
// ------------------------------------

document.getElementById("choose-existing").onclick = openWorkbook;
document.getElementById("menu-choose").onclick = () => {
    fileMenu.classList.remove("open");
    openWorkbook();
};

document.getElementById("create-new").onclick = createWorkbook;
document.getElementById("menu-create").onclick = () => {
    fileMenu.classList.remove("open");
    createWorkbook();
};

document.getElementById("menu-open-sheet").onclick = () => {
    fileMenu.classList.remove("open");
    launchWorkbook();
};


// ------------------------------------
// Startup
// ------------------------------------

async function initializeApp() {
    try {
        const settings = await invoke('get_settings');

        workbookPath = settings.workbook_path;

        if (settings.workbook_exists) {
            showWorkbookView();
        } else {
            workbookPath = null;
            showEmptyState();
        }

    } catch (error) {
        console.error("Failed to initialize app:", error);
        showEmptyState();
    }
}

initializeApp();
