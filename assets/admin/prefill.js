// The public demo's sign-in comes filled in: `window.demoLogin` is set by the
// app only when the demo resets itself.
const type = (input, value) => {
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set.call(input, value);
  input.dispatchEvent(new Event('input', { bubbles: true }));
};
const fill = () => {
  // Signed in there is a sidebar, and forms that must stay empty.
  if (document.querySelector('aside')) return;
  const email = document.querySelector('form input[type=email]');
  const password = email?.form.querySelector('input[type=password]');
  if (!password || email.dataset.filled) return;
  email.dataset.filled = '1';
  if (email.value || password.value) return;
  type(email, window.demoLogin.email);
  type(password, window.demoLogin.password);
};
new MutationObserver(fill).observe(document.documentElement, { childList: true, subtree: true });
fill();
