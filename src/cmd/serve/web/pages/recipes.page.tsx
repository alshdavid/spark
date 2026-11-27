import { h } from "preact";
import { useEffect, useState } from "preact/hooks";
import { listRecipes } from "../api.ts";
import type { Recipe } from "../api.ts";
import { AppLayout, PageHeader } from "../components/app-layout.tsx";
import { RecipeIcon } from "../components/icons.tsx";
import { ItemList } from "../components/item-list.tsx";

export function RecipesPage() {
  const [recipes, setRecipes] = useState<Recipe[]>();
  const [error, setError] = useState<string>();

  useEffect(() => {
    listRecipes()
      .then(setRecipes)
      .catch((e: Error) => setError(e.message));
  }, []);

  return (
    <AppLayout>
      <PageHeader icon={<RecipeIcon />} title="Recipes">
        <a class="button" href="/recipes/new">
          Create
        </a>
      </PageHeader>
      <div class="page-items">
        {error && <p class="banner error">{error}</p>}
        {recipes && (
          <ItemList
            empty="No recipes"
            items={recipes.map((recipe) => ({
              id: recipe.id,
              name: recipe.name,
              href: `/recipes/${recipe.id}`,
            }))}
          />
        )}
      </div>
    </AppLayout>
  );
}
