Feature: Recipes

    Background:
        Given I am logged in with email "testuser@example.com" and password "Test123!"

    Scenario: Display recipes list
        Given I am on the recipes page
        Then I should see the recipes list
        And I should see recipe cards or an empty box

    Scenario: Navigate to add recipe page
        Given I am on the recipes page
        When I click the "Add Recipe" button
        Then I should be redirected to the add recipe page

    Scenario: Navigate to recipe details
        Given I have created a recipe
        And I am on the recipes page
        When I click View Recipe on the created recipe
        Then I should be redirected to the recipe detail page

    Scenario: Add a new recipe manually
        Given I am on the add recipe page
        When I fill in the recipe form with title "E2E Manual Recipe", description "A test recipe for the box", and ingredients "1 cup flour, 2 piece eggs"
        And I click the "Save to My Box" button
        Then I should be redirected to the recipes page
        And I should see the new recipe "E2E Manual Recipe" in the list

    Scenario: Import recipe from website
        Given I am on the add recipe page
        When I click the "Import from URL" button
        And I enter URL "https://www.budgetbytes.com/creamy-garlic-chicken/" in the import dialog
        And I click the "Scrape Recipe" button
        Then I should see the scraped recipe content
        When I confirm the import
        And I click the "Save to My Box" button
        Then I should be redirected to the recipes page
        And I should see the imported recipe in the list
        When I click View Recipe on the imported recipe
        Then I should be redirected to the recipe detail page
        And I should see the recipe image

    Scenario: Search recipes by tags
        Given I have created a recipe with tags "italian,pasta"
        And I am on the recipes page
        When I enter "pasta" in the search input and press Enter
        Then I should see the created recipe in the list
        And I should see the search results
