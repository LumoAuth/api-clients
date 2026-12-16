# AdminCrossAppAccessApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminCrossAppAccessClientGet**](#admincrossappaccessclientget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client|
|[**adminCrossAppAccessClientUpdate**](#admincrossappaccessclientupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change)|
|[**adminCrossAppAccessIssuersCreate**](#admincrossappaccessissuerscreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access|
|[**adminCrossAppAccessIssuersDelete**](#admincrossappaccessissuersdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access|
|[**adminCrossAppAccessIssuersGet**](#admincrossappaccessissuersget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access|
|[**adminCrossAppAccessIssuersList**](#admincrossappaccessissuerslist) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access|
|[**adminCrossAppAccessIssuersUpdate**](#admincrossappaccessissuersupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change)|
|[**adminCrossAppAccessPoliciesCreate**](#admincrossappaccesspoliciescreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy|
|[**adminCrossAppAccessPoliciesDelete**](#admincrossappaccesspoliciesdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy|
|[**adminCrossAppAccessPoliciesGet**](#admincrossappaccesspoliciesget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy|
|[**adminCrossAppAccessPoliciesList**](#admincrossappaccesspolicieslist) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies|
|[**adminCrossAppAccessPoliciesUpdate**](#admincrossappaccesspoliciesupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change)|

# **adminCrossAppAccessClientGet**
> AdminCrossAppAccessClientGetResponse adminCrossAppAccessClientGet()


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)

const { status, data } = await apiInstance.adminCrossAppAccessClientGet(
    orgId,
    clientId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessClientGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The flags |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessClientUpdate**
> AdminCrossAppAccessClientUpdateResponse adminCrossAppAccessClientUpdate(crossAppAccessClientWrite)


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration,
    CrossAppAccessClientWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let clientId: string; // (default to undefined)
let crossAppAccessClientWrite: CrossAppAccessClientWrite; //

const { status, data } = await apiInstance.adminCrossAppAccessClientUpdate(
    orgId,
    clientId,
    crossAppAccessClientWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **crossAppAccessClientWrite** | **CrossAppAccessClientWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **clientId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessClientUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**400** | A field is invalid, or a public client should redeem assertions. |  -  |
|**403** | The client holds a privilege that the caller may not hand out. |  -  |
|**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersCreate**
> AdminCrossAppAccessIssuersCreateResponse adminCrossAppAccessIssuersCreate(crossAppAccessIssuerWrite)


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration,
    CrossAppAccessIssuerWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let crossAppAccessIssuerWrite: CrossAppAccessIssuerWrite; //

const { status, data } = await apiInstance.adminCrossAppAccessIssuersCreate(
    orgId,
    crossAppAccessIssuerWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **crossAppAccessIssuerWrite** | **CrossAppAccessIssuerWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessIssuersCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Registered |  -  |
|**400** | A field is missing, unknown or invalid (details names each one), or the issuer is already registered. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersDelete**
> MessageResponse adminCrossAppAccessIssuersDelete()


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let issuerId: string; // (default to undefined)

const { status, data } = await apiInstance.adminCrossAppAccessIssuersDelete(
    orgId,
    issuerId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **issuerId** | [**string**] |  | defaults to undefined|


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
|**200** | Removed |  -  |
|**404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersGet**
> AdminCrossAppAccessIssuersGetResponse adminCrossAppAccessIssuersGet()


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let issuerId: string; // (default to undefined)

const { status, data } = await apiInstance.adminCrossAppAccessIssuersGet(
    orgId,
    issuerId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **issuerId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessIssuersGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The trusted issuer |  -  |
|**404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersList**
> AdminCrossAppAccessIssuersListResponse adminCrossAppAccessIssuersList()

The external identity providers whose identity assertions the organization accepts, newest first.

### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminCrossAppAccessIssuersList(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessIssuersListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Trusted issuers |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersUpdate**
> AdminCrossAppAccessIssuersCreateResponse adminCrossAppAccessIssuersUpdate(crossAppAccessIssuerWrite)


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration,
    CrossAppAccessIssuerWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let issuerId: string; // (default to undefined)
let crossAppAccessIssuerWrite: CrossAppAccessIssuerWrite; //

const { status, data } = await apiInstance.adminCrossAppAccessIssuersUpdate(
    orgId,
    issuerId,
    crossAppAccessIssuerWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **crossAppAccessIssuerWrite** | **CrossAppAccessIssuerWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **issuerId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessIssuersCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**400** | A field is unknown or invalid (details names each one). |  -  |
|**404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesCreate**
> AdminCrossAppAccessPoliciesCreateResponse adminCrossAppAccessPoliciesCreate(crossAppAccessPolicyWrite)


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration,
    CrossAppAccessPolicyWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let crossAppAccessPolicyWrite: CrossAppAccessPolicyWrite; //

const { status, data } = await apiInstance.adminCrossAppAccessPoliciesCreate(
    orgId,
    crossAppAccessPolicyWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **crossAppAccessPolicyWrite** | **CrossAppAccessPolicyWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessPoliciesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created |  -  |
|**400** | A field is missing, unknown or invalid (details names each one), or the application already has a policy for this target. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesDelete**
> MessageResponse adminCrossAppAccessPoliciesDelete()


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let policyId: string; // (default to undefined)

const { status, data } = await apiInstance.adminCrossAppAccessPoliciesDelete(
    orgId,
    policyId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **policyId** | [**string**] |  | defaults to undefined|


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
|**404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesGet**
> AdminCrossAppAccessPoliciesGetResponse adminCrossAppAccessPoliciesGet()


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let policyId: string; // (default to undefined)

const { status, data } = await apiInstance.adminCrossAppAccessPoliciesGet(
    orgId,
    policyId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **policyId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessPoliciesGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The policy |  -  |
|**404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesList**
> AdminCrossAppAccessPoliciesListResponse adminCrossAppAccessPoliciesList()

Which application may obtain identity assertions for which authorization server, newest first.

### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminCrossAppAccessPoliciesList(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessPoliciesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Grant policies |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesUpdate**
> AdminCrossAppAccessPoliciesCreateResponse adminCrossAppAccessPoliciesUpdate(crossAppAccessPolicyWrite)


### Example

```typescript
import {
    AdminCrossAppAccessApi,
    Configuration,
    CrossAppAccessPolicyWrite
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminCrossAppAccessApi(configuration);

let orgId: string; // (default to undefined)
let policyId: string; // (default to undefined)
let crossAppAccessPolicyWrite: CrossAppAccessPolicyWrite; //

const { status, data } = await apiInstance.adminCrossAppAccessPoliciesUpdate(
    orgId,
    policyId,
    crossAppAccessPolicyWrite
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **crossAppAccessPolicyWrite** | **CrossAppAccessPolicyWrite**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **policyId** | [**string**] |  | defaults to undefined|


### Return type

**AdminCrossAppAccessPoliciesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated |  -  |
|**400** | A field is unknown or invalid (details names each one). |  -  |
|**404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

