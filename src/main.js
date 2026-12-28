const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
$('#date').value = new Date().toISOString().slice(0, 10);
let tx = store.get('tx', []);
function render() {
  const month = $('#month').value;
  const view = tx.filter((t) => !month || t.date.slice(0, 7) === month).sort((a, b) => (a.date < b.date ? 1 : -1));
  const tin = view.filter((t) => t.type === 'in').reduce((s, t) => s + t.amount, 0);
  const tout = view.filter((t) => t.type === 'out').reduce((s, t) => s + t.amount, 0);
  $('#s-in').textContent = vnd(tin);
  $('#s-out').textContent = vnd(tout);
  $('#s-bal').textContent = vnd(tin - tout);
  $('#s-bal').style.color = tin - tout < 0 ? '#b91c1c' : '';
  if (!view.length) { $('#list').innerHTML = '<div class="empty">Chưa có giao dịch nào' + (month ? ' trong tháng này' : '') + '. Ghi khoản đầu tiên ở trên nhé!</div>'; return; }
  $('#list').innerHTML = '<ul class="list">' + view.map((t) =>
    '<li class="list-item"><div><b>' + esc(t.cat) + '</b>' + (t.note ? ' · ' + esc(t.note) : '') + '<div class="muted">' + t.date.split('-').reverse().join('/') + '</div></div>' +
    '<div class="row" style="gap:8px"><b style="color:' + (t.type === 'in' ? '#15803d' : '#b91c1c') + '">' + (t.type === 'in' ? '+' : '−') + vnd(t.amount) + '</b><button class="btn sm danger" data-del="' + t.id + '">✕</button></div></li>'
  ).join('') + '</ul>';
}
$('#btn-add').addEventListener('click', () => {
  const amount = Number($('#amount').value) || 0;
  if (amount <= 0) { toast('Nhập số tiền lớn hơn 0'); return; }
  tx.push({ id: Date.now(), type: $('#type').value, amount: amount, cat: $('#cat').value, note: $('#note').value.trim(), date: $('#date').value || new Date().toISOString().slice(0, 10) });
  store.set('tx', tx);
  $('#amount').value = ''; $('#note').value = '';
  render(); toast('Đã ghi giao dịch');
});
$('#month').addEventListener('change', render);
$('#list').addEventListener('click', (e) => {
  const b = e.target.closest('[data-del]');
  if (!b) return;
  tx = tx.filter((t) => String(t.id) !== b.dataset.del); store.set('tx', tx); render(); toast('Đã xóa');
});
render();
