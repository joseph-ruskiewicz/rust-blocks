// Only loaded on the two full-page demos. Topcoat normally posts procedures
// separately. Run them on the render socket so they share its in-memory state.
(() => {
  const NativeSocket = window.WebSocket;
  const fetch = window.fetch.bind(window);
  const calls = new Map();
  let socket;
  // Topcoat allocates render IDs from 1 upward.
  let sequence = Number.MAX_SAFE_INTEGER;
  window.WebSocket = class extends NativeSocket {
    constructor(url, protocol) {
      super(url, protocol);
      if (protocol !== 'topcoat-runtime' || new URL(url, location.href).host !== location.host) return;
      socket = this;
      this.addEventListener('message', event => {
        if (!calls.size) return;
        const {run, frame} = JSON.parse(event.data);
        const call = calls.get(run);
        if (!call) return;
        event.stopImmediatePropagation();
        calls.delete(run);
        clearTimeout(call.timer);
        call.resolve(Response.json(frame, {status: frame?.t === 'error' ? 500 : 200}));
      });
      this.addEventListener('close', () => {
        if (socket !== this) return;
        for (const call of calls.values()) {
          clearTimeout(call.timer);
          call.reject(Error('Chat disconnected'));
        }
        calls.clear();
      });
    }
  };
  window.fetch = (url, options) => {
    if (typeof url !== 'string' || !url.startsWith('/_topcoat/runtime/procedures/') ||
        options?.method !== 'POST') return fetch(url, options);
    return new Promise((resolve, reject) => {
      const run = sequence--;
      const send = () => {
        if (!calls.has(run)) return;
        socket.send(JSON.stringify({run, method:'POST', path:url,
          headers:{'Content-Type':'application/json'}, body:options.body}));
      };
      if (!socket || socket.readyState > NativeSocket.OPEN) {
        reject(Error('Chat unavailable. Reload the page.'));
        return;
      }
      const timer = setTimeout(() => {
        calls.delete(run);
        reject(Error('Chat action timed out'));
      }, 15000);
      calls.set(run, {resolve,reject,timer});
      if (socket.readyState === NativeSocket.OPEN) send();
      else socket.addEventListener('open', send, {once:true});
    });
  };
})();
