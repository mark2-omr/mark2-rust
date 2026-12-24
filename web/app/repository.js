const REPOSITORY = 'https://repository.mark2.org/';

/**
 * Loads a survey from the repository: its name, and its layouts with their names and rows.
 */
export async function fetchSurvey(id) {
  const response = await fetch(`${REPOSITORY}${id}.json`);
  if (!response.ok) throw new Error(`${response.url}: ${response.status}`);

  const survey = await response.json();
  const layouts = property(survey, 'payloads').map(layout => ({
    name: property(layout, 'name'),
    rows: property(layout, 'values'),
  }));
  if (!layouts.length) throw new Error('The survey has no layouts');
  return { name: property(survey, 'name'), layouts };
}

/** Returns a property whose name can be in upper or lower case. */
function property(object, name) {
  const key = Object.keys(object).find(key => key.toLowerCase() === name);
  return object[key];
}
