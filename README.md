# A simple time tracker for contractors

This was built with Tauri in vanilla HTML, CSS and Javascript with a Rust backend.

![image](src/AppExampleImage.png)

# Data handling

Data is written to `.xlsx` files. This is to take advantage of styling and native functions like `SUM()`. **Start Tracking** writes the start time, and pressing **Stop Tracking** writes the end time in the file while also consuming the **Session Note**, if written. The presented "Elapsed Time" is a delta calculated by the app. **This means you can safely close the time tracker app at any point during an active session.**

There is a folder button at the top for managing multiple timesheet files (creating, opening, selecting).

# Intended Workflow

The intended usage for the app is for contractors to record their time, **easily append notes of their time spent**, and ship a file without unnecessary additional notation. It's very basic. It's useful for me, and I hope it's useful for you.