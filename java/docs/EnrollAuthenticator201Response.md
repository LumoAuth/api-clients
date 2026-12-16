

# EnrollAuthenticator201Response


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | [**IdEnum**](#IdEnum) |  |  [optional] |
|**state** | [**StateEnum**](#StateEnum) |  |  [optional] |
|**otpauthUri** | **String** |  |  [optional] |
|**secret** | **String** |  |  |
|**secretGrouped** | **String** |  |  [optional] |
|**qrDataUri** | **String** |  |  [optional] |
|**expiresAt** | **OffsetDateTime** |  |  [optional] |
|**maskedPhone** | **String** |  |  |
|**resendAfter** | **Integer** | Seconds until a new code may be requested |  [optional] |
|**maskedEmail** | **String** |  |  |
|**deepLink** | **String** | https://&lt;server&gt;/push-auth/enroll?d&#x3D;… — an Android App Link / iOS Universal Link that opens the authenticator app on a phone (falls back to a help page without it). |  [optional] |
|**deepLinkAndroid** | **String** | Same link as an intent:// URL pinned to the Android app package, for pages served from this host (Chrome keeps same-site App Links in the browser). Null when it is not available. |  [optional] |
|**activationCode** | **String** |  |  |
|**publicKey** | **Object** | WebAuthn PublicKeyCredentialCreationOptions |  |



## Enum: IdEnum

| Name | Value |
|---- | -----|
| PASSKEY_PENDING | &quot;passkey:pending&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: StateEnum

| Name | Value |
|---- | -----|
| PENDING | &quot;pending&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



