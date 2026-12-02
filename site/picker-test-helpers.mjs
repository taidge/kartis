// Activate the same trigger and option as a user without scrolling the chart away
// during frame-by-frame paint checks. Glory commits each interaction on a frame.
export async function chooseInPage(field, choice) {
  const trigger = field.querySelector('[role=combobox]');
  const entries = [...field.querySelectorAll('select option:not([data-gly-placeholder])')];
  const index = typeof choice === 'number' ? choice : entries.findIndex(entry => entry.value === choice);
  if (!entries[index]) throw Error('Unknown choice ' + choice + ' for ' + field.id);
  async function waitExpanded(expanded) {
    for (let frame = 0; frame < 10; frame++) {
      if (trigger.getAttribute('aria-expanded') === String(expanded)) return;
      if (window.advanceChartFrame) window.advanceChartFrame();
      else await new Promise(requestAnimationFrame);
    }
    throw Error('Picker did not ' + (expanded ? 'open: ' : 'close: ') + field.id);
  }
  trigger.click();
  await waitExpanded(true);
  const list = document.getElementById(trigger.getAttribute('aria-controls'));
  list.querySelectorAll('[role=option]')[index].click();
  await waitExpanded(false);
}

export function choose(field, choice) {
  return field.evaluate(chooseInPage, choice);
}
