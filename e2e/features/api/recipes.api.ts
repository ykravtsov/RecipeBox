import type { Page } from "@playwright/test";
import { apiUrl } from "../support/config";

export class RecipesApi {
  constructor(private readonly page: Page) {}

  async create(recipe: {
    title: string;
    ingredients: { name: string; quantity: string; unit: string }[];
    steps: string[];
    tags?: string[];
    description?: string;
  }): Promise<void> {
    const token = await this.page.evaluate(() => localStorage.getItem("authToken"));
    const response = await fetch(`${apiUrl}/recipes`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Authorization: `Bearer ${token}`,
      },
      body: JSON.stringify(recipe),
    });
    if (!response.ok) {
      throw new Error(`Failed to create recipe: ${response.status} ${await response.text()}`);
    }
  }
}
