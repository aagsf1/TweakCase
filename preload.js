'use strict';
const { contextBridge, ipcRenderer } = require('electron');
contextBridge.exposeInMainWorld('api', {
  modos: () => ipcRenderer.invoke('modos'),
  escolher: (id) => ipcRenderer.send('escolher', id),
  fechar: () => ipcRenderer.send('fechar'),
  aoSelecionar: (fn) => ipcRenderer.on('selecao', (_e, t) => fn(t)),
  cfg: {
    ler: () => ipcRenderer.invoke('cfg:ler'),
    salvar: (cfg, iniciar) => ipcRenderer.invoke('cfg:salvar', cfg, iniciar),
    fechar: () => ipcRenderer.send('cfg:fechar'),
  },
});
