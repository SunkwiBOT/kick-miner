// ! The Home's « select / edit » mode: the only state that shows the accounts' boxes and grips,
// in the list and on the cards; out of it no account can be ticked nor dragged.
type HomeSelectionStateType = { on: boolean; ids: string[] };

export const homeSelection = $state<HomeSelectionStateType>({ on: false, ids: [] });

export const startHomeSelection = (): void => {
  homeSelection.on = true;
  homeSelection.ids = [];
};

export const stopHomeSelection = (): void => {
  homeSelection.on = false;
  homeSelection.ids = [];
};

export const toggleHomeSelected = (id: string): void => {
  homeSelection.ids = homeSelection.ids.includes(id)
    ? homeSelection.ids.filter((x) => x !== id)
    : [...homeSelection.ids, id];
};

export const setHomeSelected = (ids: string[]): void => {
  homeSelection.ids = ids;
};
