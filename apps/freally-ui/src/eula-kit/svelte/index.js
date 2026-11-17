/**
 * ⛔⛔ THE FREALLY EULA FORM: its Svelte layer. The form as Svelte 5 components, its blocks from
 * `../core/eula.js`, in `../css/eula.css`'s classes. It mirrors the React layer
 * (`../react/eula-react.js`) piece for piece: the same names, the same props, the same markup,
 * held equal by the kit's parity test.
 *
 *   <script>
 *     import { EulaForm } from './eula-kit/svelte';
 *     import './eula-kit/css/eula.css';
 *   </script>
 *   <EulaForm {words} text={status.text} onAgree={agree} onDecline={decline} {busy} {error} />
 *
 * ⛔ Synced, never edited (`check-eula-kit.mjs`).
 */

export { default as EulaForm } from './EulaForm.svelte';
export { default as EulaNotice } from './EulaNotice.svelte';
export { default as EulaText } from './EulaText.svelte';
