import type { WorkspacesData } from '../plugin-host/types.ts';

export interface UndoEntry {
  label: string;
  snapshot: WorkspacesData;
}

export class UndoStack {
  private entries: UndoEntry[] = [];
  private readonly maxDepth: number;

  constructor(maxDepth = 15) {
    this.maxDepth = maxDepth;
  }

  push(label: string, snapshot: WorkspacesData): void {
    const cloned = JSON.parse(JSON.stringify(snapshot)) as WorkspacesData;
    this.entries.push({ label, snapshot: cloned });
    if (this.entries.length > this.maxDepth) {
      this.entries.shift();
    }
  }

  pop(): UndoEntry | null {
    return this.entries.pop() ?? null;
  }

  canUndo(): boolean {
    return this.entries.length > 0;
  }

  clear(): void {
    this.entries = [];
  }
}
