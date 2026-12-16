

# PushEnrollmentStarted


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **String** | Send it back as {id} of …/verify to poll the enrollment. It is not the enrollment secret. |  [optional] |
|**state** | [**StateEnum**](#StateEnum) |  |  [optional] |
|**qrDataUri** | **String** |  |  [optional] |
|**deepLink** | **String** | https://&lt;server&gt;/push-auth/enroll?d&#x3D;… — an Android App Link / iOS Universal Link that opens the authenticator app on a phone (falls back to a help page without it). |  [optional] |
|**deepLinkAndroid** | **String** | Same link as an intent:// URL pinned to the Android app package, for pages served from this host (Chrome keeps same-site App Links in the browser). Null when it is not available. |  [optional] |
|**activationCode** | **String** |  |  |
|**expiresAt** | **OffsetDateTime** |  |  [optional] |



## Enum: StateEnum

| Name | Value |
|---- | -----|
| PENDING | &quot;pending&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



