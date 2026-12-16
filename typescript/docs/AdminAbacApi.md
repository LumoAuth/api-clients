# AdminAbacApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**abacAttributesCreate**](#abacattributescreate) | **POST** /orgs/{orgId}/api/v1/abac/attributes | Create an attribute definition|
|[**abacAttributesDelete**](#abacattributesdelete) | **DELETE** /orgs/{orgId}/api/v1/abac/attributes/{id} | Delete an attribute definition|
|[**abacAttributesGet**](#abacattributesget) | **GET** /orgs/{orgId}/api/v1/abac/attributes/{id} | Get an attribute definition|
|[**abacAttributesList**](#abacattributeslist) | **GET** /orgs/{orgId}/api/v1/abac/attributes | List attribute definitions|
|[**abacPoliciesCreate**](#abacpoliciescreate) | **POST** /orgs/{orgId}/api/v1/abac/policies | Create an ABAC policy|
|[**abacPoliciesDelete**](#abacpoliciesdelete) | **DELETE** /orgs/{orgId}/api/v1/abac/policies/{id} | Delete an ABAC policy|
|[**abacPoliciesGet**](#abacpoliciesget) | **GET** /orgs/{orgId}/api/v1/abac/policies/{id} | Get an ABAC policy|
|[**abacPoliciesList**](#abacpolicieslist) | **GET** /orgs/{orgId}/api/v1/abac/policies | List ABAC policies|
|[**abacPoliciesToggle**](#abacpoliciestoggle) | **POST** /orgs/{orgId}/api/v1/abac/policies/{id}/toggle | Toggle a policy between active and inactive|
|[**patchAbacAttributesUpdate**](#patchabacattributesupdate) | **PATCH** /orgs/{orgId}/api/v1/abac/attributes/{id} | Partially update an attribute definition|
|[**patchAbacPoliciesUpdate**](#patchabacpoliciesupdate) | **PATCH** /orgs/{orgId}/api/v1/abac/policies/{id} | Partially update an ABAC policy|
|[**putAbacAttributesUpdate**](#putabacattributesupdate) | **PUT** /orgs/{orgId}/api/v1/abac/attributes/{id} | Update an attribute definition|
|[**putAbacPoliciesUpdate**](#putabacpoliciesupdate) | **PUT** /orgs/{orgId}/api/v1/abac/policies/{id} | Update an ABAC policy|

# **abacAttributesCreate**
> AbacAttributesCreateResponse abacAttributesCreate(abacAttributesCreateRequest)


### Example

```typescript
import {
    AdminAbacApi,
    Configuration,
    AbacAttributesCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let abacAttributesCreateRequest: AbacAttributesCreateRequest; //

const { status, data } = await apiInstance.abacAttributesCreate(
    orgId,
    abacAttributesCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **abacAttributesCreateRequest** | **AbacAttributesCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AbacAttributesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created |  -  |
|**403** | An active policy already reads an attribute of this name and covers permissions that the caller does not hold. |  -  |
|**409** | An attribute with this slug already exists |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacAttributesDelete**
> MessageResponse abacAttributesDelete()


### Example

```typescript
import {
    AdminAbacApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.abacAttributesDelete(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**MessageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Deleted |  -  |
|**403** | System and built-in attribute definitions cannot be deleted. Also refused when an active policy reads the attribute and covers permissions that the caller does not hold: only a full administrator, or an administrator who holds those permissions, can create, delete or change the kind, data type or default value of such an attribute. |  -  |
|**404** | Attribute definition not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacAttributesGet**
> AbacAttributesGetResponse abacAttributesGet()


### Example

```typescript
import {
    AdminAbacApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.abacAttributesGet(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**AbacAttributesGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Attribute definition |  -  |
|**404** | Attribute definition not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacAttributesList**
> AbacAttributesListResponse abacAttributesList()


### Example

```typescript
import {
    AdminAbacApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let page: number; //Page number. (optional) (default to 1)
let limit: number; //Attribute definitions per page (1 to 100). (optional) (default to 25)
let type: 'user' | 'resource' | 'environment'; //Only attributes of this type. (optional) (default to undefined)
let search: string; //Attributes whose name, slug or description contains this text (case-sensitive). (optional) (default to undefined)

const { status, data } = await apiInstance.abacAttributesList(
    orgId,
    page,
    limit,
    type,
    search
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] | Page number. | (optional) defaults to 1|
| **limit** | [**number**] | Attribute definitions per page (1 to 100). | (optional) defaults to 25|
| **type** | [**&#39;user&#39; | &#39;resource&#39; | &#39;environment&#39;**]**Array<&#39;user&#39; &#124; &#39;resource&#39; &#124; &#39;environment&#39;>** | Only attributes of this type. | (optional) defaults to undefined|
| **search** | [**string**] | Attributes whose name, slug or description contains this text (case-sensitive). | (optional) defaults to undefined|


### Return type

**AbacAttributesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Paginated attribute definitions |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacPoliciesCreate**
> AbacPoliciesCreateResponse abacPoliciesCreate(abacPoliciesCreateRequest)


### Example

```typescript
import {
    AdminAbacApi,
    Configuration,
    AbacPoliciesCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let abacPoliciesCreateRequest: AbacPoliciesCreateRequest; //

const { status, data } = await apiInstance.abacPoliciesCreate(
    orgId,
    abacPoliciesCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **abacPoliciesCreateRequest** | **AbacPoliciesCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AbacPoliciesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created |  -  |
|**400** | Invalid effect, priority (a whole number from 0 to 1000), resourceType or action (empty, longer than 100 characters, or naming no action), or policy conditions. &#x60;action&#x60; is one action, several separated by commas (&#x60;read, write&#x60;), or &#x60;*&#x60;. |  -  |
|**409** | A policy with this slug already exists |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacPoliciesDelete**
> MessageResponse abacPoliciesDelete()


### Example

```typescript
import {
    AdminAbacApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.abacPoliciesDelete(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**MessageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Deleted |  -  |
|**403** | System and built-in policies cannot be deleted. Also refused when the change removes, switches off or narrows an active deny policy and the caller could not allow what it denies: that needs a full administrator, or the permission &#x60;&lt;resourceType&gt;.&lt;action&gt;&#x60; for every action of the policy. |  -  |
|**404** | Policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacPoliciesGet**
> AbacPoliciesGetResponse abacPoliciesGet()


### Example

```typescript
import {
    AdminAbacApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.abacPoliciesGet(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**AbacPoliciesGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Policy |  -  |
|**404** | Policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacPoliciesList**
> AbacPoliciesListResponse abacPoliciesList()


### Example

```typescript
import {
    AdminAbacApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let action: string; //Only policies that name this action, alone or in a comma-separated list. `*` lists the policies that name `*`. (optional) (default to undefined)
let page: number; //Page number. (optional) (default to 1)
let limit: number; //Policies per page (1 to 100). (optional) (default to 25)
let resourceType: string; //Only policies for this resource type. (optional) (default to undefined)
let isActive: boolean; //Only active (`true`) or inactive (`false`) policies. (optional) (default to undefined)
let search: string; //Policies whose name, slug or description contains this text (case-sensitive). (optional) (default to undefined)

const { status, data } = await apiInstance.abacPoliciesList(
    orgId,
    action,
    page,
    limit,
    resourceType,
    isActive,
    search
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **action** | [**string**] | Only policies that name this action, alone or in a comma-separated list. &#x60;*&#x60; lists the policies that name &#x60;*&#x60;. | (optional) defaults to undefined|
| **page** | [**number**] | Page number. | (optional) defaults to 1|
| **limit** | [**number**] | Policies per page (1 to 100). | (optional) defaults to 25|
| **resourceType** | [**string**] | Only policies for this resource type. | (optional) defaults to undefined|
| **isActive** | [**boolean**] | Only active (&#x60;true&#x60;) or inactive (&#x60;false&#x60;) policies. | (optional) defaults to undefined|
| **search** | [**string**] | Policies whose name, slug or description contains this text (case-sensitive). | (optional) defaults to undefined|


### Return type

**AbacPoliciesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Paginated policies |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **abacPoliciesToggle**
> AbacPoliciesToggleResponse abacPoliciesToggle()


### Example

```typescript
import {
    AdminAbacApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.abacPoliciesToggle(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**AbacPoliciesToggleResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Toggled policy |  -  |
|**403** | System and built-in policies cannot be modified. Also refused when the change removes, switches off or narrows an active deny policy and the caller could not allow what it denies: that needs a full administrator, or the permission &#x60;&lt;resourceType&gt;.&lt;action&gt;&#x60; for every action of the policy. |  -  |
|**404** | Policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAbacAttributesUpdate**
> PutAbacAttributesUpdateResponse patchAbacAttributesUpdate(putAbacAttributesUpdateRequest)


### Example

```typescript
import {
    AdminAbacApi,
    Configuration,
    PutAbacAttributesUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)
let putAbacAttributesUpdateRequest: PutAbacAttributesUpdateRequest; //

const { status, data } = await apiInstance.patchAbacAttributesUpdate(
    orgId,
    id,
    putAbacAttributesUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAbacAttributesUpdateRequest** | **PutAbacAttributesUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**PutAbacAttributesUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**403** | System and built-in attribute definitions cannot be modified. Also refused when an active policy reads the attribute and covers permissions that the caller does not hold: only a full administrator, or an administrator who holds those permissions, can create, delete or change the kind, data type or default value of such an attribute. |  -  |
|**404** | Attribute definition not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAbacPoliciesUpdate**
> PutAbacPoliciesUpdateResponse patchAbacPoliciesUpdate(putAbacPoliciesUpdateRequest)


### Example

```typescript
import {
    AdminAbacApi,
    Configuration,
    PutAbacPoliciesUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)
let putAbacPoliciesUpdateRequest: PutAbacPoliciesUpdateRequest; //

const { status, data } = await apiInstance.patchAbacPoliciesUpdate(
    orgId,
    id,
    putAbacPoliciesUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAbacPoliciesUpdateRequest** | **PutAbacPoliciesUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**PutAbacPoliciesUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**400** | Invalid effect, priority, resourceType or action (empty, longer than 100 characters, or naming no action), or policy conditions |  -  |
|**403** | System and built-in policies cannot be modified. Also refused when the change removes, switches off or narrows an active deny policy and the caller could not allow what it denies: that needs a full administrator, or the permission &#x60;&lt;resourceType&gt;.&lt;action&gt;&#x60; for every action of the policy. |  -  |
|**404** | Policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAbacAttributesUpdate**
> PutAbacAttributesUpdateResponse putAbacAttributesUpdate(putAbacAttributesUpdateRequest)


### Example

```typescript
import {
    AdminAbacApi,
    Configuration,
    PutAbacAttributesUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)
let putAbacAttributesUpdateRequest: PutAbacAttributesUpdateRequest; //

const { status, data } = await apiInstance.putAbacAttributesUpdate(
    orgId,
    id,
    putAbacAttributesUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAbacAttributesUpdateRequest** | **PutAbacAttributesUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**PutAbacAttributesUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**403** | System and built-in attribute definitions cannot be modified. Also refused when an active policy reads the attribute and covers permissions that the caller does not hold: only a full administrator, or an administrator who holds those permissions, can create, delete or change the kind, data type or default value of such an attribute. |  -  |
|**404** | Attribute definition not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAbacPoliciesUpdate**
> PutAbacPoliciesUpdateResponse putAbacPoliciesUpdate(putAbacPoliciesUpdateRequest)


### Example

```typescript
import {
    AdminAbacApi,
    Configuration,
    PutAbacPoliciesUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAbacApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)
let putAbacPoliciesUpdateRequest: PutAbacPoliciesUpdateRequest; //

const { status, data } = await apiInstance.putAbacPoliciesUpdate(
    orgId,
    id,
    putAbacPoliciesUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAbacPoliciesUpdateRequest** | **PutAbacPoliciesUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**PutAbacPoliciesUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**400** | Invalid effect, priority, resourceType or action (empty, longer than 100 characters, or naming no action), or policy conditions |  -  |
|**403** | System and built-in policies cannot be modified. Also refused when the change removes, switches off or narrows an active deny policy and the caller could not allow what it denies: that needs a full administrator, or the permission &#x60;&lt;resourceType&gt;.&lt;action&gt;&#x60; for every action of the policy. |  -  |
|**404** | Policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

