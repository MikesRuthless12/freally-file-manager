/** Props a test can change after mounting, as a parent would. */
export function reactiveProps<T extends object>(initial: T): T {
  const props = $state(initial);
  return props;
}
