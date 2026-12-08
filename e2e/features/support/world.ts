import { setWorldConstructor, World } from "@cucumber/cucumber";
import type { Browser, BrowserContext, Page } from "playwright";
import { RecipesApi } from "../api/recipes.api";
import { HomePage } from "../pages/home.page";
import { ImportDialogPage } from "../pages/import-dialog.page";
import { LoginPage } from "../pages/login.page";
import { RecipeDetailPage } from "../pages/recipe-detail.page";
import { RecipeFormPage } from "../pages/recipe-form.page";
import { RecipesPage } from "../pages/recipes.page";
import { RegisterPage } from "../pages/register.page";

export class CustomWorld extends World {
  browser!: Browser;
  context!: BrowserContext;
  page!: Page;
  scrapedRecipeTitle: string | null = null;
  createdRecipeTitle = "";
  enteredEmail = "";
  enteredPassword = "";

  loginPage(): LoginPage {
    return new LoginPage(this.page);
  }

  registerPage(): RegisterPage {
    return new RegisterPage(this.page);
  }

  recipesPage(): RecipesPage {
    return new RecipesPage(this.page);
  }

  recipeFormPage(): RecipeFormPage {
    return new RecipeFormPage(this.page);
  }

  importDialog(): ImportDialogPage {
    return new ImportDialogPage(this.page);
  }

  recipeDetailPage(): RecipeDetailPage {
    return new RecipeDetailPage(this.page);
  }

  homePage(): HomePage {
    return new HomePage(this.page);
  }

  recipesApi(): RecipesApi {
    return new RecipesApi(this.page);
  }
}

setWorldConstructor(CustomWorld);
