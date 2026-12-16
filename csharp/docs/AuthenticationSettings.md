# LumoAuth.ApiClient.Model.AuthenticationSettings
Authentication settings (entity defaults merged with the stored values). Any other stored key is returned as-is; secret-looking keys (e.g. initial_access_tokens) are redacted.

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**PasskeyEnabled** | **bool** |  | [optional] 
**Passkeys** | [**AuthenticationSettingsPasskeys**](AuthenticationSettingsPasskeys.md) |  | [optional] 
**MfaRequired** | **bool** |  | [optional] 
**MfaMethods** | **List&lt;string&gt;** |  | [optional] 
**MfaSmsEnabled** | **bool** |  | [optional] 
**MfaPolicy** | [**AuthenticationSettingsMfaPolicy**](AuthenticationSettingsMfaPolicy.md) |  | [optional] 
**PushAuthRequired** | **bool** |  | [optional] 
**PushAppName** | **string** |  | [optional] 
**SocialLoginEnabled** | **bool** | Legacy. Switches on the older social sign-in flow that uses social_configs and social_providers. Social sign-in on the hosted sign-in page follows the enabled social providers, not this flag. | [optional] 
**SocialProviders** | **List&lt;string&gt;** |  | [optional] 
**SocialConfigs** | **Dictionary&lt;string, Dictionary&lt;string, Object&gt;&gt;** | Per-provider OAuth credentials keyed by provider (google, github, microsoft, facebook, apple, linkedin). Each value is a free-form object of provider fields (client_id, hosted_domain, tenant_id, team_id, key_id, ...); the secret fields client_secret and private_key are returned as the redaction marker {\&quot;configured\&quot;: true, \&quot;redacted\&quot;: true} when set, null otherwise. | [optional] 
**PasswordMinLength** | **int** | Legacy; mirrored by password_policy.min_length. | [optional] 
**PasswordRequireSpecial** | **bool** | Legacy; mirrored by password_policy.require_special. | [optional] 
**PasswordPolicy** | [**AuthenticationSettingsPasswordPolicy**](AuthenticationSettingsPasswordPolicy.md) |  | [optional] 
**PasswordRotationPolicy** | [**AuthenticationSettingsPasswordRotationPolicy**](AuthenticationSettingsPasswordRotationPolicy.md) |  | [optional] 
**NoMfaAction** | **string** |  | [optional] 
**SessionTimeout** | **int** | Idle timeout in seconds. | [optional] 
**DynamicClientRegistrationEnabled** | **bool** |  | [optional] 
**CimdEnabled** | **bool** | Accept Client ID Metadata Documents (an https URL as client_id). On by default on every plan; set false to opt the organization out. | [optional] [default to true]
**CimdAllowedDomains** | **List&lt;string&gt;** |  | [optional] 
**CimdLocalhostRedirectPolicy** | **string** |  | [optional] 
**XaaIdpEnabled** | **bool** | Cross App Access, identity provider role - issue identity assertions (plan feature delegation_chains). | [optional] 
**XaaResourceEnabled** | **bool** | Cross App Access, resource role - accept identity assertions of trusted issuers (plan feature delegation_chains). | [optional] 
**XaaResourceRequireScope** | **bool** | Refuse an identity assertion that has no scope claim. | [optional] 
**ProgressiveProfiling** | [**AuthenticationSettingsProgressiveProfiling**](AuthenticationSettingsProgressiveProfiling.md) |  | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

