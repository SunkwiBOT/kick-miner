import { getContext, setContext } from "svelte";

const ADDRESS_TARGET = Symbol("address-target");

type AddressTargetType = () => string | null;

// ! Inside a flow bound to one page of the site (the sign-in's activate page, its code filled in),
// every link written as the site's address opens that page; the text keeps the address as written.
export const provideAddressTarget = (target: AddressTargetType): void => {
  setContext(ADDRESS_TARGET, target);
};

export const addressTarget = (): AddressTargetType | undefined =>
  getContext<AddressTargetType | undefined>(ADDRESS_TARGET);
