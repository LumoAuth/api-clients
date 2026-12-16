

# AuthorizationDetailsTypeWrite

Fields of POST /admin/authorization-details-types (type and name are required there) and PATCH /admin/authorization-details-types/{typeId} (only the fields that are sent change; type cannot change).

## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**type** | **String** | 1 to 128 characters of a name or URI: letters, digits and URI characters, starting with a letter or digit, no spaces. Unique in the organization. |  [optional] |
|**name** | **String** |  |  [optional] |
|**description** | **String** |  |  [optional] |
|**allowedFields** | [**List&lt;AllowedFieldsEnum&gt;**](#List&lt;AllowedFieldsEnum&gt;) | null (the default) &#x3D; every common field. |  [optional] |
|**allowedActions** | **List&lt;String&gt;** | null (the default) &#x3D; any action. |  [optional] |



## Enum: List&lt;AllowedFieldsEnum&gt;

| Name | Value |
|---- | -----|
| ACTIONS | &quot;actions&quot; |
| LOCATIONS | &quot;locations&quot; |
| DATATYPES | &quot;datatypes&quot; |
| IDENTIFIER | &quot;identifier&quot; |
| PRIVILEGES | &quot;privileges&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



