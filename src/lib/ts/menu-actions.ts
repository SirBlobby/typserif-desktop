export interface MenuAction {
  label: string;
  icon: string;
  color?: string;
  danger?: boolean;
  run: () => void;
}

export interface CreateOption {
  label: string;
  description: string;
  icon: string;
  color: string;
  run: () => void;
}
