/**
 * Session-scoped write queue. A PTY input chunk may wait behind an earlier
 * write; a disconnect/reconnect during that wait must invalidate the chunk.
 *
 * The caller owns error reporting and decides whether to continue its queue.
 */
export function queueTerminalWrite(
  previous:Promise<unknown>,
  sessionId:string,
  data:string,
  activeSession:()=>string|null,
  write:(sessionId:string,data:string)=>Promise<unknown>,
):Promise<void> {
  return previous.catch(()=>{}).then(async()=>{
    if(activeSession()!==sessionId)return;
    await write(sessionId,data);
  });
}

/** Count the active IPC call and all waiting chunks before retaining input. */
export class TerminalWriteQueue {
  private tail: Promise<void> = Promise.resolve();
  private chunks = 0;
  private bytes = 0;
  private readonly maxChunks: number;
  private readonly maxBytes: number;
  constructor(maxChunks = 128, maxBytes = 256 * 1024) {
    this.maxChunks = maxChunks;
    this.maxBytes = maxBytes;
  }

  enqueue(sessionId: string, data: string, activeSession: () => string | null,
          write: (sessionId: string, data: string) => Promise<unknown>): Promise<void> | null {
    if (this.chunks >= this.maxChunks || data.length > this.maxBytes - this.bytes) return null;
    const size = new TextEncoder().encode(data).length;
    if (size > this.maxBytes - this.bytes) return null;
    this.bytes += size;
    this.chunks++;
    const task = queueTerminalWrite(this.tail, sessionId, data, activeSession, write).finally(() => {
      this.chunks--;
      this.bytes -= size;
    });
    this.tail = task.catch(() => {});
    return task;
  }
}
