## Dolisty 0.2.1

**Windows:** download `Dolisty-0.2.1-x64.msi` (or the zip that holds it) and run it. The setup wizard shows the license, asks you to accept it, then installs Dolisty for all users (Windows asks for permission) and adds it to the Start menu. Uninstall it from Apps & features.

**Linux:** use the AppImage (`chmod +x` and run it) or install the `.deb`.

### What's new

* **Title bar inside the window.** Dolisty now draws its own title bar with the logo and minimize, maximize/restore and close buttons. Drag it to move the window, double-click it to maximize, and drag any edge to resize. Windows snap layouts, rounded corners and the window shadow still work.
* **The app icon everywhere.** The checkmark icon is built into Dolisty.exe in ten sizes from 16 to 256 px, with simpler drawings for the smallest sizes, so it is sharp in the taskbar, the title bar, Alt+Tab, the Start menu and Apps & features.
* **Fits small windows.** Below 1100 points wide, compact mode turns on by itself and the sort, group and theme options move into a View options menu. Below 760 points the sidebar becomes a drawer behind the menu button, the header takes two rows, boards show one column at a time, the week calendar becomes a list, and dialogs shrink to fit. Making the window wide again restores your own compact setting.
* **Proper setup wizard** for the Windows installer: license agreement, Install and Finish buttons.
* **Starts on more Windows machines.** If OpenGL is not available (some virtual machines and remote desktops), Dolisty falls back to Direct3D, and if neither works it explains why in a message instead of closing silently.

Your tasks stay in one file on your computer (`%APPDATA%\Dolisty\data.json` on Windows). To bring tasks over from the old 2DoListy app, export a JSON backup there and import it in Dolisty under Settings → Data.
