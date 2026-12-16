

# AuthenticationSettings

Authentication settings (entity defaults merged with the stored values). Any other stored key is returned as-is; secret-looking keys (e.g. initial_access_tokens) are redacted.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**passkeyEnabled** | **Boolean** |  |  [optional] |
|**passkeys** | [**AuthenticationSettingsPasskeys**](AuthenticationSettingsPasskeys.md) |  |  [optional] |
|**mfaRequired** | **Boolean** |  |  [optional] |
|**mfaMethods** | **List&lt;String&gt;** |  |  [optional] |
|**mfaSmsEnabled** | **Boolean** |  |  [optional] |
|**mfaPolicy** | [**AuthenticationSettingsMfaPolicy**](AuthenticationSettingsMfaPolicy.md) |  |  [optional] |
|**pushAuthRequired** | **Boolean** |  |  [optional] |
|**pushAppName** | **String** |  |  [optional] |
|**socialLoginEnabled** | **Boolean** | Legacy. Switches on the older social sign-in flow that uses social_configs and social_providers. Social sign-in on the hosted sign-in page follows the enabled social providers, not this flag. |  [optional] |
|**socialProviders** | **List&lt;String&gt;** |  |  [optional] |
|**socialConfigs** | **Map&lt;String, Map&lt;String, Object&gt;&gt;** | Per-provider OAuth credentials keyed by provider (google, github, microsoft, facebook, apple, linkedin). Each value is a free-form object of provider fields (client_id, hosted_domain, tenant_id, team_id, key_id, ...); the secret fields client_secret and private_key are returned as the redaction marker {\&quot;configured\&quot;: true, \&quot;redacted\&quot;: true} when set, null otherwise. |  [optional] |
|**passwordMinLength** | **Integer** | Legacy; mirrored by password_policy.min_length. |  [optional] |
|**passwordRequireSpecial** | **Boolean** | Legacy; mirrored by password_policy.require_special. |  [optional] |
|**passwordPolicy** | [**AuthenticationSettingsPasswordPolicy**](AuthenticationSettingsPasswordPolicy.md) |  |  [optional] |
|**passwordRotationPolicy** | [**AuthenticationSettingsPasswordRotationPolicy**](AuthenticationSettingsPasswordRotationPolicy.md) |  |  [optional] |
|**noMfaAction** | [**NoMfaActionEnum**](#NoMfaActionEnum) |  |  [optional] |
|**sessionTimeout** | **Integer** | Idle timeout in seconds. |  [optional] |
|**dynamicClientRegistrationEnabled** | **Boolean** |  |  [optional] |
|**cimdEnabled** | **Boolean** | Accept Client ID Metadata Documents (an https URL as client_id). On by default on every plan; set false to opt the organization out. |  [optional] |
|**cimdAllowedDomains** | **List&lt;String&gt;** |  |  [optional] |
|**cimdLocalhostRedirectPolicy** | [**CimdLocalhostRedirectPolicyEnum**](#CimdLocalhostRedirectPolicyEnum) |  |  [optional] |
|**xaaIdpEnabled** | **Boolean** | Cross App Access, identity provider role - issue identity assertions (plan feature delegation_chains). |  [optional] |
|**xaaResourceEnabled** | **Boolean** | Cross App Access, resource role - accept identity assertions of trusted issuers (plan feature delegation_chains). |  [optional] |
|**xaaResourceRequireScope** | **Boolean** | Refuse an identity assertion that has no scope claim. |  [optional] |
|**progressiveProfiling** | [**AuthenticationSettingsProgressiveProfiling**](AuthenticationSettingsProgressiveProfiling.md) |  |  [optional] |



## Enum: NoMfaActionEnum

| Name | Value |
|---- | -----|
| ALLOW | &quot;allow&quot; |
| PROMPT | &quot;prompt&quot; |
| EMAIL | &quot;email&quot; |
| BLOCK | &quot;block&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: CimdLocalhostRedirectPolicyEnum

| Name | Value |
|---- | -----|
| WARN | &quot;warn&quot; |
| BLOCK | &quot;block&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



