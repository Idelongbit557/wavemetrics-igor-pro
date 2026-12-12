<h1 align="center">Wavemetrics Igor Pro - Scientific Data Analysis and Graphing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2b8a3e?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Wavemetrics Igor Pro - time-series analysis, curve fitting, scientific graphing, experiment scripting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Wavemetrics Igor Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Click to Install</h2>

<p align="center">
  <a href="https://idelongbit557.github.io/wavemetrics-igor-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Wavemetrics Igor Pro

Wavemetrics Igor Pro is a technical graphing and data analysis application from WaveMetrics for Windows. It is built around time-series acquisition, publication-quality plotting, curve fitting, and a built-in programming language used to automate measurement workflows in laboratory settings.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 3 GHz or faster |
| RAM | 4 GB | 16 GB or more |
| Display | 1280 x 800 | 1920 x 1080 or higher |
| Storage | 500 MB free | 2 GB free SSD |
| Data format | Igor Pro 8 or later experiment files | Current Igor Pro version with HDF5 and NetCDF support |

## Recipes

### Recipe 1: Load a CSV of measurements into a wave

Bring a plain text export from an instrument into Igor as a numeric wave.

1. Choose **Data > Load Waves > Load General Text**.
2. Select the CSV file and click **Open** in the file dialog.
3. In the Load General Text dialog, set the delimiter to comma and preview the columns.
4. Click **Do It** to create one wave per column.

**Gotcha:** Header lines and non-numeric cells become NaN, so set the "Skip lines" field before loading.

### Recipe 2: Plot two channels against time

Create an XY graph from a time wave and a signal wave.

1. In the Data Browser, select the time wave, then Ctrl-click the signal wave.
2. Choose **Windows > New Graph** or press Ctrl+G.
3. Pick **XY Trace** as the plot type and confirm the X wave assignment.
4. Adjust axis ranges by double-clicking each axis.

**Gotcha:** If the X wave is not strictly monotonic, Igor draws connecting lines in file order, not sorted time order.

### Recipe 3: Fit an exponential decay to a trace

Extract a decay constant from a single recorded transient.

1. Make the signal plot the active window.
2. Choose **Analysis > Curve Fitting** to open the Curve Fit dialog.
3. Select the **exp_XOffset** function and assign the Y and X waves.
4. Set initial guesses for tau, then click **Curve Fit**.

**Gotcha:** A poor initial tau guess causes the fit to diverge, so estimate it from the time to reach 37 percent of peak.

### Recipe 4: Smooth noise before peak detection

Reduce high-frequency noise on a raw trace without shifting peaks.

1. Duplicate the source wave with **Data > Duplicate Wave**.
2. Choose **Analysis > Smooth** and pick a Savitzky-Golay filter.
3. Set the window size to an odd number and the polynomial order to 4.
4. Store the result in the duplicate wave, keeping the original intact.

**Gotcha:** Even window sizes are rejected, and a window wider than the feature smears real peaks.

### Recipe 5: Automate a repeated analysis with a procedure

Run the same load, fit, and export sequence across many files.

1. Open **Windows > Procedure Window** and create a new procedure file.
2. Write a function that calls `LoadWave`, runs the fit, and appends results to a wave.
3. Save the file with a `.ipf` extension in the User Procedures folder.
4. Run the function from the command line or bind it to a menu item.

**Gotcha:** Procedure edits require **Macros > Compile** before the new code takes effect.

### Recipe 6: Export a graph for publication

Produce a high-resolution figure with embedded fonts.

1. Make the graph the active window.
2. Choose **File > Save Graphics**.
3. Select PDF or EPS format and set the resolution for raster elements.
4. Enable font embedding and choose the target page size.

**Gotcha:** EPS export drops transparency, so flatten semi-transparent fills before saving.
​
## FAQ

### How does Igor Pro handle large time-series waves?

Igor stores waves in contiguous memory and supports waves of tens of millions of points, with chunked loading for files that exceed available RAM.

### Can Igor Pro acquire data directly from instruments?

Yes. The built-in VDT and NIDAQ tools, plus user-written XOPs, read from serial, GPIB, and DAQ hardware during an experiment.

### What is an XOP in Igor Pro?
​
An XOP is an external operation module written in C or C++ that extends Igor with new functions, typically for hardware drivers or fast computation.

### Does Igor Pro support Python or MATLAB interop?

Igor can call Python through the Python XOP and exchange waves with MATLAB via the MATLAB XOP, passing arrays in both directions.

## Notes

Igor Pro and WaveMetrics are trademarks of WaveMetrics, Inc. Windows is a trademark of Microsoft Corporation. Feature names and menu paths reflect current releases and may differ in older versions.

<!-- m:e7f0947b12 -->
