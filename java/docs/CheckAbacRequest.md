

# CheckAbacRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**resourceType** | **String** |  |  |
|**action** | **String** |  |  |
|**resourceId** | **String** |  |  [optional] |
|**userId** | **UUID** | Ask about this user instead of the caller. Needs the &#x60;authz:check&#x60; scope. Required with an API key. |  [optional] |
|**environment** | **Map&lt;String, Object&gt;** | Values of defined environment attributes. |  [optional] |



