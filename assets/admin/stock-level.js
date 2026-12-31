// A plugin renderer: a stock figure marked by how close it is to running out.
{
  show(el, value) {
    const n = Number(value ?? 0);
    const mark = document.createElement('span');
    mark.className = `d-chip ${n === 0 ? 'd-bad' : n < 5 ? 'd-warn' : 'd-good'}`;
    mark.textContent = n;
    el.append(mark);
  },
}
