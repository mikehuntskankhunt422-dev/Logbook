const { app, BrowserWindow, Menu, shell } = require('electron');
const path = require('path');
function create() {
  const win = new BrowserWindow({
    width: 1000, height: 860, minWidth: 380, minHeight: 500,
    title: 'Representation Ratio',
    icon: path.join(__dirname, 'icon.png'),
    backgroundColor: '#ffe3dc',
    webPreferences: { contextIsolation: true, nodeIntegration: false }
  });
  win.loadFile(path.join(__dirname, 'index.html'));
  win.webContents.setWindowOpenHandler(({ url }) => { shell.openExternal(url); return { action: 'deny' }; });
}
Menu.setApplicationMenu(null);
app.whenReady().then(create);
app.on('window-all-closed', () => app.quit());
