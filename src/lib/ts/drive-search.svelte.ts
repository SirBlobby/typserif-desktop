import { TEXT_FILTER, type SearchToken } from "#lib/ts/search-filters";

class DriveSearch {
  text = $state("");
  tokens = $state<SearchToken[]>([]);

  get active() {
    return this.text.trim() !== "" || this.tokens.length > 0;
  }

  get documentText() {
    return this.tokens.find((token) => token.key === TEXT_FILTER)?.value ?? null;
  }

  add(token: SearchToken) {
    this.tokens = [...this.tokens.filter((other) => other.key !== token.key), token];
    this.text = "";
  }

  remove(key: string) {
    this.tokens = this.tokens.filter((token) => token.key !== key);
  }

  clear() {
    this.text = "";
    this.tokens = [];
  }
}

export const driveSearch = new DriveSearch();
