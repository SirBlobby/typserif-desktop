export interface Toast {
  id: number;
  message: string;
  actionLabel?: string;
  action?: () => void | Promise<void>;
}

const DEFAULT_DURATION_MS = 8000;
const MAX_TOASTS = 3;

let nextId = 1;
const timers = new Map<number, ReturnType<typeof setTimeout>>();

export const toasts = $state<{ list: Toast[] }>({ list: [] });

export function dismissToast(id: number) {
  clearTimeout(timers.get(id));
  timers.delete(id);
  toasts.list = toasts.list.filter((toast) => toast.id !== id);
}

export function showToast(toast: Omit<Toast, "id">, durationMs = DEFAULT_DURATION_MS): number {
  const id = nextId++;
  toasts.list = [...toasts.list.slice(-(MAX_TOASTS - 1)), { ...toast, id }];
  timers.set(id, setTimeout(() => dismissToast(id), durationMs));
  return id;
}

export async function runToastAction(toast: Toast) {
  dismissToast(toast.id);
  try {
    await toast.action?.();
  } catch (error) {
    showToast({ message: error instanceof Error ? error.message : String(error) || "That could not be undone." });
  }
}
