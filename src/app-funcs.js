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
        await refreshTrackingState();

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
        await refreshTrackingState();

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
            await refreshTrackingState();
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

// ------------------------------------
// Start/Stop feature
// ------------------------------------

const startButton = document.getElementById("start-button");
const stopButton = document.getElementById("stop-button");
let trackingStartTimestamp = null;
let timerInterval = null;

function updateTimer() {
    const timerDisplay = document.getElementById("elapsed-time");

    if (!timerDisplay || trackingStartTimestamp === null) return;

    const elapsed = Math.max(
        0,
        Math.floor((Date.now() - trackingStartTimestamp) / 1000)
    );

    const hours = Math.floor(elapsed / 3600);
    const minutes = Math.floor((elapsed % 3600) / 60);
    const seconds = elapsed % 60;

    timerDisplay.textContent = [
        String(hours).padStart(2, "0"),
        String(minutes).padStart(2, "0"),
        String(seconds).padStart(2, "0")
    ].join(":");
}

function setTrackingUI(isTracking, startTimestamp = null) {
    document.body.classList.toggle("is-tracking", isTracking);

    startButton.hidden = isTracking;
    stopButton.hidden = !isTracking;

    trackingStartTimestamp = isTracking ? startTimestamp : null;

    if (timerInterval !== null) {
        clearInterval(timerInterval);
        timerInterval = null;
    }

    if (isTracking) {
        updateTimer();
        timerInterval = setInterval(updateTimer, 1000);
    } else {
        const timerDisplay = document.getElementById("elapsed-time");
        if (timerDisplay) timerDisplay.textContent = "00:00:00";
    }
}

async function refreshTrackingState() {
    if (!workbookPath) {
        setTrackingUI(false);
        return;
    }

    try {
        const state = await invoke("get_tracking_state", {
            path: workbookPath
        });

        setTrackingUI(
            state.is_tracking,
            state.start_timestamp
        );
    } catch (error) {
        console.error("Failed to retrieve tracking state:", error);
        setTrackingUI(false);
    }
}

startButton.addEventListener("click", async () => {
    try {
        const state = await invoke("start_tracking", {
            path: workbookPath
        });

        setTrackingUI(
            state.is_tracking,
            state.start_timestamp
        );
    } catch (error) {
        console.error("Failed to start tracking:", error);
    }
});

stopButton.addEventListener("click", async () => {
    try {
        const noteInput = document.getElementById("session-note");

        const state = await invoke("stop_tracking", {
            path: workbookPath,
            note: noteInput ? noteInput.value : ""
        });

        // Clear the note only after Rust successfully saves it.
        if (noteInput) {
            noteInput.value = "";
        }

        setTrackingUI(
            state.is_tracking,
            state.start_timestamp
        );
    } catch (error) {
        console.error("Failed to stop tracking:", error);
    }
});