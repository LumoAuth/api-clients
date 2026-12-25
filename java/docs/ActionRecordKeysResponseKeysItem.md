

# ActionRecordKeysResponseKeysItem


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**kty** | [**KtyEnum**](#KtyEnum) |  |  |
|**kid** | **String** |  |  |
|**use** | **String** |  |  [optional] |
|**alg** | **String** |  |  |
|**lumoKeyStatus** | [**LumoKeyStatusEnum**](#LumoKeyStatusEnum) | active: signs now. rotated: replaced, still trusted for the records it signed. revoked: an administrator revoked it; treat its records with care. removed: the signing key was deleted. |  [optional] |



## Enum: KtyEnum

| Name | Value |
|---- | -----|
| RSA | &quot;RSA&quot; |
| EC | &quot;EC&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: LumoKeyStatusEnum

| Name | Value |
|---- | -----|
| ACTIVE | &quot;active&quot; |
| ROTATED | &quot;rotated&quot; |
| REVOKED | &quot;revoked&quot; |
| REMOVED | &quot;removed&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



