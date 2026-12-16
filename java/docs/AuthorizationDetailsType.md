

# AuthorizationDetailsType

An RFC 9396 authorization details type that the organization's applications may request in a user sign-in.

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**id** | **Integer** |  |  |
|**type** | **String** | The identifier that a request names in authorization_details[].type. Cannot change. |  |
|**name** | **String** | Shown on the consent page. |  |
|**description** | **String** | Shown on the consent page under the name. |  |
|**allowedFields** | [**List&lt;AllowedFieldsEnum&gt;**](#List&lt;AllowedFieldsEnum&gt;) | The common fields that a request of this type may carry; null &#x3D; all of them. |  |
|**allowedActions** | **List&lt;String&gt;** | The values that actions may hold; null &#x3D; any value. |  |
|**createdAt** | **OffsetDateTime** |  |  |
|**updatedAt** | **OffsetDateTime** |  |  |



## Enum: List&lt;AllowedFieldsEnum&gt;

| Name | Value |
|---- | -----|
| ACTIONS | &quot;actions&quot; |
| LOCATIONS | &quot;locations&quot; |
| DATATYPES | &quot;datatypes&quot; |
| IDENTIFIER | &quot;identifier&quot; |
| PRIVILEGES | &quot;privileges&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



