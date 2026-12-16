# AdminPermissionsApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminPermissionsCreate**](#adminpermissionscreate) | **POST** /orgs/{orgId}/api/v1/admin/permissions | Create a custom permission for the organization|
|[**adminPermissionsDelete**](#adminpermissionsdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/permissions/{permissionId} | Delete a custom permission|
|[**adminPermissionsGet**](#adminpermissionsget) | **GET** /orgs/{orgId}/api/v1/admin/permissions/{permissionId} | Get a single permission|
|[**adminPermissionsList**](#adminpermissionslist) | **GET** /orgs/{orgId}/api/v1/admin/permissions | List all available permissions for the organization|
|[**adminPermissionsUpdate**](#adminpermissionsupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/permissions/{permissionId} | Update a permission|
|[**adminPermissionsUsage**](#adminpermissionsusage) | **GET** /orgs/{orgId}/api/v1/admin/permissions/{permissionId}/usage | Get permission usage (roles assigned to this permission)|
|[**adminScopesCreate**](#adminscopescreate) | **POST** /orgs/{orgId}/api/v1/admin/scopes | Create a custom OAuth scope|
|[**adminScopesDelete**](#adminscopesdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/scopes/{scopeId} | Delete a custom OAuth scope|
|[**adminScopesList**](#adminscopeslist) | **GET** /orgs/{orgId}/api/v1/admin/scopes | List OAuth scopes|

# **adminPermissionsCreate**
> AdminPermissionsCreateResponse adminPermissionsCreate(adminPermissionsCreateRequest)


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration,
    AdminPermissionsCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let adminPermissionsCreateRequest: AdminPermissionsCreateRequest; //

const { status, data } = await apiInstance.adminPermissionsCreate(
    orgId,
    adminPermissionsCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminPermissionsCreateRequest** | **AdminPermissionsCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPermissionsCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created permission |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminPermissionsDelete**
> MessageResponse adminPermissionsDelete()


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let permissionId: string; // (default to undefined)

const { status, data } = await apiInstance.adminPermissionsDelete(
    orgId,
    permissionId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **permissionId** | [**string**] |  | defaults to undefined|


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

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminPermissionsGet**
> AdminPermissionsGetResponse adminPermissionsGet()


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let permissionId: string; // (default to undefined)

const { status, data } = await apiInstance.adminPermissionsGet(
    orgId,
    permissionId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **permissionId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPermissionsGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Permission |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminPermissionsList**
> AdminPermissionsListResponse adminPermissionsList()


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let page: number; //Page number. (optional) (default to 1)
let limit: number; //Permissions per page (1 to 100). (optional) (default to 25)
let search: string; //Permissions whose name or slug contains this text (case-sensitive). (optional) (default to undefined)
let resource: string; //Only permissions on this resource. (optional) (default to undefined)
let sortBy: 'name' | 'slug' | 'resource' | 'action' | 'createdAt'; //Sort field. (optional) (default to 'name')
let sortDir: 'ASC' | 'DESC'; //Sort direction. (optional) (default to 'ASC')

const { status, data } = await apiInstance.adminPermissionsList(
    orgId,
    page,
    limit,
    search,
    resource,
    sortBy,
    sortDir
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] | Page number. | (optional) defaults to 1|
| **limit** | [**number**] | Permissions per page (1 to 100). | (optional) defaults to 25|
| **search** | [**string**] | Permissions whose name or slug contains this text (case-sensitive). | (optional) defaults to undefined|
| **resource** | [**string**] | Only permissions on this resource. | (optional) defaults to undefined|
| **sortBy** | [**&#39;name&#39; | &#39;slug&#39; | &#39;resource&#39; | &#39;action&#39; | &#39;createdAt&#39;**]**Array<&#39;name&#39; &#124; &#39;slug&#39; &#124; &#39;resource&#39; &#124; &#39;action&#39; &#124; &#39;createdAt&#39;>** | Sort field. | (optional) defaults to 'name'|
| **sortDir** | [**&#39;ASC&#39; | &#39;DESC&#39;**]**Array<&#39;ASC&#39; &#124; &#39;DESC&#39;>** | Sort direction. | (optional) defaults to 'ASC'|


### Return type

**AdminPermissionsListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Permissions |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminPermissionsUpdate**
> AdminPermissionsCreateResponse adminPermissionsUpdate(adminPermissionsUpdateRequest)


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration,
    AdminPermissionsUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let permissionId: string; // (default to undefined)
let adminPermissionsUpdateRequest: AdminPermissionsUpdateRequest; //

const { status, data } = await apiInstance.adminPermissionsUpdate(
    orgId,
    permissionId,
    adminPermissionsUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminPermissionsUpdateRequest** | **AdminPermissionsUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **permissionId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPermissionsCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated permission |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminPermissionsUsage**
> AdminPermissionsUsageResponse adminPermissionsUsage()


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let permissionId: string; // (default to undefined)

const { status, data } = await apiInstance.adminPermissionsUsage(
    orgId,
    permissionId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **permissionId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPermissionsUsageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Usage |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminScopesCreate**
> AdminScopesCreateResponse adminScopesCreate(adminScopesCreateRequest)


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration,
    AdminScopesCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let adminScopesCreateRequest: AdminScopesCreateRequest; //

const { status, data } = await apiInstance.adminScopesCreate(
    orgId,
    adminScopesCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminScopesCreateRequest** | **AdminScopesCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminScopesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created scope |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminScopesDelete**
> MessageResponse adminScopesDelete()


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)
let scopeId: string; // (default to undefined)

const { status, data } = await apiInstance.adminScopesDelete(
    orgId,
    scopeId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **scopeId** | [**string**] |  | defaults to undefined|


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

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminScopesList**
> AdminScopesListResponse adminScopesList()


### Example

```typescript
import {
    AdminPermissionsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminPermissionsApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminScopesList(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminScopesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Scopes |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

