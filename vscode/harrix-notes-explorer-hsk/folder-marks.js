/** @typedef {'expand' | 'collapse'} FolderMark */

// Keep the two v1 workspace keys for existing installations, but only one mark per path in memory.
const STATE_KEYS = {
  expand: 'harrixNotesExplorerHsk.alwaysExpandFolders.v1',
  collapse: 'harrixNotesExplorerHsk.alwaysCollapseFolders.v1',
};

class FolderMarks {
  /**
   * @param {import('vscode').Memento} workspaceState
   * @param {(p: string) => string} normalizeFsPath
   */
  constructor(workspaceState, normalizeFsPath) {
    this._state = workspaceState;
    this._normalize = normalizeFsPath;
    /** @type {Map<string, FolderMark>} */
    this._marks = new Map();
    // A stale entry in both lists resolves to collapse, just like a blocked branch.
    for (const mark of /** @type {const} */ (['expand', 'collapse'])) {
      const stored = workspaceState.get(STATE_KEYS[mark]);
      if (!Array.isArray(stored)) {
        continue;
      }
      for (const folderPath of stored) {
        if (typeof folderPath === 'string' && folderPath) {
          this._marks.set(this._normalize(folderPath), mark);
        }
      }
    }
  }

  /** @param {string} folderPath */
  get(folderPath) {
    return this._marks.get(this._normalize(folderPath));
  }

  /** @param {FolderMark} mark */
  list(mark) {
    const paths = [];
    for (const [key, value] of this._marks) {
      if (value === mark) {
        paths.push(key);
      }
    }
    return paths;
  }

  /**
   * @param {string} folderPath
   * @param {FolderMark} mark
   */
  async set(folderPath, mark) {
    const key = this._normalize(folderPath);
    if (this._marks.get(key) === mark) {
      return false;
    }
    this._marks.set(key, mark);
    await this._save();
    return true;
  }

  /**
   * @param {string} folderPath
   * @param {FolderMark} mark
   */
  async clear(folderPath, mark) {
    const key = this._normalize(folderPath);
    if (this._marks.get(key) !== mark) {
      return false;
    }
    this._marks.delete(key);
    await this._save();
    return true;
  }

  async _save() {
    await Promise.all([
      this._state.update(STATE_KEYS.expand, this.list('expand')),
      this._state.update(STATE_KEYS.collapse, this.list('collapse')),
    ]);
  }
}

module.exports = { FolderMarks };
