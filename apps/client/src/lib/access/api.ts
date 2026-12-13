import { invalidateSession } from '$lib/access/session';
import { graphql } from '$lib/hub/generated';
import type { Hub, HubResult } from '$lib/hub/hub';

const LOGIN = graphql(`
  mutation Login($input: LoginInput!) {
    login(input: $input) {
      token
    }
  }
`);

const SIGN_IN_BROWSER = graphql(`
  mutation SignInBrowser($input: LoginInput!) {
    signInBrowser(input: $input) {
      expiresAt
    }
  }
`);

const CLAIM_DEVICE_TOKEN = graphql(`
  mutation ClaimDeviceToken($claim: String!) {
    claimDeviceToken(claim: $claim) {
      token
    }
  }
`);

const ISSUE_COMMAND_LINE_TOKEN = graphql(`
  mutation IssueCommandLineToken($computer: String!) {
    issueCommandLineToken(computer: $computer) {
      token
    }
  }
`);

const LOGOUT = graphql(`
  mutation Logout {
    logout
  }
`);

const ME = graphql(`
  query Me {
    me {
      id
      username
      totpEnabled
    }
  }
`);

/** What the operator types to sign in. `totpCode` is left out when the account has no second factor (OD-2). */
export interface LoginInput {
  readonly username: string;
  readonly password: string;
  readonly totpCode?: string;
}

/** The access calls of the hub (SEC-002, API-003) as plain functions of a `Hub` (WP-11 H-3). */
export interface AccessApi {
  /** The access token on success. The caller keeps it only until it has written it to the key store (CLI-003). */
  login(input: LoginInput): Promise<HubResult<string>>;
  /**
   * Signs a browser in: the hub sets the `HttpOnly` cookie `__Host-anima` with the token, which script never sees
   * (CLI-003, D-3). The value is only when that token ends.
   */
  signInBrowser(input: LoginInput): Promise<HubResult<string>>;
  /**
   * The token of this device on a hosted hub, for the one-time claim the cloud gave with its invite (R-129). The hub
   * answers only a device of its link that joined with that invite. The caller keeps the token only until it has
   * written it to the key store (CLI-003).
   */
  claimDeviceToken(claim: string): Promise<HubResult<string>>;
  /**
   * A token for the `anima` program on `computer`, linked to the app's token of this request: it ends when that token
   * ends (R-383). The caller gives it to `anima auth adopt` and keeps it no longer (CLI-003).
   */
  issueCommandLineToken(computer: string): Promise<HubResult<string>>;
  /** Ends the token on the hub; for a browser the hub also clears the cookie (K7). */
  logout(): Promise<HubResult<boolean>>;
  /** Who the stored token belongs to; `UNAUTHENTICATED` when there is none or it is no longer valid. */
  me(): Promise<HubResult<{ readonly id: string; readonly username: string; readonly totpEnabled: boolean }>>;
}

function mapValue<T, U>(result: HubResult<T>, pick: (value: T) => U): HubResult<U> {
  return result.ok ? { ok: true, value: pick(result.value) } : result;
}

export function accessApi(hub: Pick<Hub, 'request'>): AccessApi {
  return {
    login: async (input) => mapValue(await hub.request(LOGIN, { input }), (value) => value.login.token),
    signInBrowser: async (input) => {
      invalidateSession();
      const result = await hub.request(SIGN_IN_BROWSER, { input });
      invalidateSession();
      return mapValue(result, (value) => value.signInBrowser.expiresAt);
    },
    claimDeviceToken: async (claim) =>
      mapValue(await hub.request(CLAIM_DEVICE_TOKEN, { claim }), (value) => value.claimDeviceToken.token),
    issueCommandLineToken: async (computer) =>
      mapValue(await hub.request(ISSUE_COMMAND_LINE_TOKEN, { computer }), (value) => value.issueCommandLineToken.token),
    logout: async () => {
      invalidateSession();
      const result = await hub.request(LOGOUT, {});
      invalidateSession();
      return mapValue(result, (value) => value.logout);
    },
    me: async () => mapValue(await hub.request(ME, {}), (value) => value.me),
  };
}
