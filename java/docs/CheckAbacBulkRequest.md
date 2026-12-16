

# CheckAbacBulkRequest


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**checks** | **List&lt;Map&lt;String, Object&gt;&gt;** | Each {\&quot;resourceType\&quot;, \&quot;action\&quot;, \&quot;resourceId\&quot;}. |  |
|**userId** | **UUID** | Ask about this user instead of the caller, for every check. Needs the &#x60;authz:check&#x60; scope (or the &#x60;authz.check&#x60; permission). Required with an API key. |  [optional] |
|**environment** | **Map&lt;String, Object&gt;** |  |  [optional] |



