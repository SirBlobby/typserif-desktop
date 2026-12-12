export function handleError({ error }: { error: unknown }) {
  console.error(error);
  return { message: error instanceof Error ? error.message : String(error) };
}
