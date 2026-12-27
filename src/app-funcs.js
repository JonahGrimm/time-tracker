const appWindow = window.__TAURI__.window.getCurrentWindow();
const { open, save } = window.__TAURI__.dialog;
const { invoke } = window.__TAURI__.core;
let workbookPath = null;

// ------------------------------------
// General app update
// ------------------------------------

async function updateAll() {
    await refreshTrackingState();
    await refreshHourlyRate();
    await refreshWorkbookTotals();
    await refreshSessions();
}

document.getElementById("refresh-button").addEventListener("click", async () => {
    const button = document.getElementById("refresh-button");

    if (!workbookPath || button.disabled) return;

    button.disabled = true;
    button.classList.add("spinning");
    
    try {
        await updateAll();
    } finally {
        button.disabled = false;
        button.classList.remove("spinning");
    }
});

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
        await updateAll();

    } catch (error) {
        console.error("Failed to open workbook:", error);
        DisplayError("Failed to open workbook");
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
        await updateAll();

    } catch (error) {
        console.error("Failed to create workbook:", error);
        DisplayError("Failed to create workbook");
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
        DisplayError("Failed to open timesheet");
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
// Hourly rate feature
// ------------------------------------

const hourlyRateInput = document.getElementById("hourly-rate");

async function refreshHourlyRate() {
    if (!workbookPath) return;

    try {
        const rate = await invoke("get_hourly_rate", {
            path: workbookPath
        });

        hourlyRateInput.value = `$${rate.toFixed(2)}`;
    } catch (error) {
        console.error("Failed to retrieve hourly rate:", error);
        DisplayError("Failed to retrieve hourly rate.");
    }
}

hourlyRateInput.addEventListener("change", async () => {
    if (!workbookPath) return;

    // Remove currency formatting and parse the number.
    const rate = parseFloat(
        hourlyRateInput.value.replace(/[$,]/g, "")
    );

    if (!Number.isFinite(rate) || rate < 0) {
        await refreshHourlyRate();
        return;
    }

    try {
        await invoke("set_hourly_rate", {
            path: workbookPath,
            rate
        });

        // Normalize the displayed value.
        hourlyRateInput.value = `$${rate.toFixed(2)}`;

    } catch (error) {
        console.error("Failed to save hourly rate:", error);
        DisplayError("Failed to save hourly rate. Is the timesheet file opened? It must be closed."); 
        await refreshHourlyRate();
    }
});

// ------------------------------------
// Startup
// ------------------------------------

async function initializeApp() {
    try {
        const settings = await invoke('get_settings');

        workbookPath = settings.workbook_path;

        if (settings.workbook_exists) {
            showWorkbookView();
            await updateAll();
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
        DisplayError("Failed to start tracking. Is the timesheet file opened? It must be closed.");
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
        await refreshWorkbookTotals();
    } catch (error) {
        console.error("Failed to stop tracking:", error);
        DisplayError("Failed to stop tracking. Is the timesheet file opened? It must be closed.");
    }
});

// ------------------------------------
// Error messaging
// ------------------------------------

let errorTimeout = null;

function DisplayError(message) {
    const toast = document.getElementById("error-toast");
    const messageElement = document.getElementById("error-message");

    if (!toast || !messageElement) return;

    // Update message
    messageElement.textContent = message;

    // Reset existing timeout
    clearTimeout(errorTimeout);

    // Show notification
    toast.classList.add("show");

    // Hide after 800ms
    errorTimeout = setTimeout(() => {
        toast.classList.remove("show");
    }, 2000);
}

// ------------------------------------
// Workbook totals
// ------------------------------------

function formatHours(decimalHours) {
    const totalMinutes = Math.round(decimalHours * 60);

    const hours = Math.floor(totalMinutes / 60);
    const minutes = totalMinutes % 60;

    return `${hours}h ${minutes}m`;
}

function formatCurrency(amount) {
    return new Intl.NumberFormat("en-US", {
        style: "currency",
        currency: "USD"
    }).format(amount);
}

async function refreshWorkbookTotals() {
    if (!workbookPath) return;

    try {
        const totals = await invoke("get_workbook_totals", {
            path: workbookPath
        });

        // Today's totals
        document.getElementById("today-hours").textContent =
            formatHours(totals.today_hours);

        document.getElementById("today-money").textContent =
            formatCurrency(totals.today_earnings);

        // Billing period totals
        document.getElementById("billing-hours").textContent =
            formatHours(totals.billing_hours);

        document.getElementById("billing-money").textContent =
            formatCurrency(totals.billing_earnings);

    } catch (error) {
        console.error("Failed to retrieve workbook totals:", error);
        DisplayError("Failed to retrieve workbook totals");
    }
}

// ------------------------------------
// Sessions
// ------------------------------------

const sessionsList = document.getElementById("sessions-list");
const periodSelect = document.getElementById("period-select");
periodSelect.addEventListener("change", refreshSessions);

function formatSessionTime(time) {
    if (!time) return "";

    const [hours, minutes] = time.split(":").map(Number);

    const period = hours >= 12 ? "PM" : "AM";
    const displayHours = hours % 12 || 12;

    return `${String(displayHours).padStart(2, "0")}:${String(minutes).padStart(2, "0")} ${period}`;
}

function formatSessionDuration(decimalHours) {
    if (decimalHours == null) return "";

    const totalMinutes = Math.round(decimalHours * 60);
    const hours = Math.floor(totalMinutes / 60);
    const minutes = totalMinutes % 60;

    if (hours === 0) return `${minutes}m`;
    if (minutes === 0) return `${hours}h`;

    return `${hours}h ${minutes}m`;
}

async function refreshSessions() {
    if (!workbookPath) return;

    try {
        const sessions = await invoke("get_sessions", {
            path: workbookPath,
            period: periodSelect.value
        });

        sessionsList.replaceChildren();

        if (sessions.length === 0) {
            const emptyMessage = document.createElement("div");
            emptyMessage.className = "sessions-empty";
            emptyMessage.textContent = "No sessions found.";
            sessionsList.appendChild(emptyMessage);
            return;
        }

        for (const session of sessions) {
            const sessionElement = document.createElement("div");
            sessionElement.className = "session";

            const sessionInfo = document.createElement("div");
            sessionInfo.className = "session-info";

            const sessionNote = document.createElement("span");
            sessionNote.className = "session-note";
            sessionNote.textContent = session.note || "Untitled session";
            sessionNote.title = session.note || "Untitled session";
            if (!session.note) sessionNote.classList.add("untitled");

            const sessionTime = document.createElement("span");
            sessionTime.className = "session-time";

            const startTime = formatSessionTime(session.start_time);
            const endTime = session.end_time
                ? formatSessionTime(session.end_time)
                : "In progress";

            sessionTime.textContent = `${startTime} – ${endTime}`;

            const sessionDuration = document.createElement("span");
            sessionDuration.className = "session-duration";

            sessionDuration.textContent = session.duration_hours != null
                ? formatSessionDuration(session.duration_hours)
                : "Tracking";

            sessionInfo.append(sessionNote, sessionTime);
            sessionElement.append(sessionInfo, sessionDuration);

            sessionsList.appendChild(sessionElement);
        }
    } catch (error) {
        console.error("Failed to retrieve sessions:", error);
    }
}