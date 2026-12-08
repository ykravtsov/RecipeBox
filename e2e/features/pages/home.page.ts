import { expect, type Page } from "@playwright/test";
import { baseUrl } from "../support/config";

export class HomePage {
  constructor(private readonly page: Page) {}

  async expectOpen(): Promise<void> {
    await expect(this.page).toHaveURL(new RegExp(`${baseUrl.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}/?$`));
    await expect(this.page.getByRole("heading", { name: /Digital Sommelier/ })).toBeVisible();
  }
}
