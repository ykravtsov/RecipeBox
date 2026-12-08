import { expect, type Page } from "@playwright/test";

export class ImportDialogPage {
  constructor(private readonly page: Page) {}

  async enterUrl(url: string): Promise<void> {
    const dialog = this.page.getByRole("dialog");
    await dialog.getByRole("heading", { name: "Import from URL" }).waitFor();
    await dialog.getByPlaceholder("https://www.example.com/recipe-page").fill(url);
  }

  async scrape(): Promise<void> {
    await this.page.getByRole("dialog").getByRole("button", { name: "Scrape Recipe" }).click();
  }

  async expectPreview(): Promise<string> {
    const title = this.page.getByRole("dialog").getByRole("heading", { level: 3 });
    await expect(title).toBeVisible({ timeout: 90000 });
    const text = (await title.textContent())?.trim() ?? "";
    expect(text.length).toBeGreaterThan(0);
    return text;
  }

  async confirm(): Promise<void> {
    const dialog = this.page.getByRole("dialog");
    const thumbnail = dialog.locator("button img").first();
    if (await thumbnail.count()) {
      await thumbnail.click();
    }
    await dialog.getByRole("button", { name: "Confirm & Import" }).click();
  }
}
