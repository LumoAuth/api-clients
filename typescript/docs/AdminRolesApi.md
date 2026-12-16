# AdminRolesApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminRolesAddPermissions**](#adminrolesaddpermissions) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Add permission(s) to a role|
|[**adminRolesAddUser**](#adminrolesadduser) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Assign a user to a role|
|[**adminRolesCreate**](#adminrolescreate) | **POST** /orgs/{orgId}/api/v1/admin/roles | Create a new role|
|[**adminRolesDelete**](#adminrolesdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Delete a role|
|[**adminRolesGet**](#adminrolesget) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Get a single role by ID or slug|
|[**adminRolesGetPermissions**](#adminrolesgetpermissions) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Get role permissions|
|[**adminRolesGetUsers**](#adminrolesgetusers) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Get users assigned to a role|
|[**adminRolesList**](#adminroleslist) | **GET** /orgs/{orgId}/api/v1/admin/roles | List all roles in the organization|
|[**adminRolesRemovePermission**](#adminrolesremovepermission) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions/{permissionId} | Remove a permission from a role|
|[**adminRolesRemoveUser**](#adminrolesremoveuser) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users/{userId} | Remove a user from a role|
|[**adminRolesUpdatePermissions**](#adminrolesupdatepermissions) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Update role permissions (replaces all)|
|[**patchAdminRolesUpdate**](#patchadminrolesupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role|
|[**putAdminRolesUpdate**](#putadminrolesupdate) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role|

# **adminRolesAddPermissions**
> MessageResponse adminRolesAddPermissions(adminRolesAddPermissionsRequest)

Needs `roles.assign-permissions` and `roles.edit`. Takes `permissionId` or a list `permissionIds`. Every id is judged before anything changes: an unknown id is 400 (`Unknown permission: <id>`), and a built-in permission that the caller does not hold is 403 (the organization\'s own permissions need nothing more). Either refusal adds nothing. A permission that the role already holds is left as it is. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole request with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

### Example

```typescript
import {
    AdminRolesApi,
    Configuration,
    AdminRolesAddPermissionsRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let adminRolesAddPermissionsRequest: AdminRolesAddPermissionsRequest; //

const { status, data } = await apiInstance.adminRolesAddPermissions(
    orgId,
    roleId,
    adminRolesAddPermissionsRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminRolesAddPermissionsRequest** | **AdminRolesAddPermissionsRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


### Return type

**MessageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Added; message reports how many permissions were added |  -  |
|**400** | No permissionId / permissionIds, an id that is not a whole number, an unknown id, or a permission reserved for the platform |  -  |
|**403** | A built-in permission that the caller does not hold, a system role, or too few admin seats for the holders that the role would make administrators (&#x60;plan_limit_reached&#x60;) |  -  |
|**404** | Role not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesAddUser**
> MessageResponse adminRolesAddUser(adminRolesAddUserRequest)


### Example

```typescript
import {
    AdminRolesApi,
    Configuration,
    AdminRolesAddUserRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let adminRolesAddUserRequest: AdminRolesAddUserRequest; //

const { status, data } = await apiInstance.adminRolesAddUser(
    orgId,
    roleId,
    adminRolesAddUserRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminRolesAddUserRequest** | **AdminRolesAddUserRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


### Return type

**MessageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Assigned |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesCreate**
> AdminRolesCreateResponse adminRolesCreate(adminRolesCreateRequest)

Optional `permissions` is a list of permission slugs. Giving it needs `roles.assign-permissions` as well as `roles.create`, and every built-in permission must be one that the caller holds (the organization\'s own permissions need nothing more); otherwise the answer is 403 and no role is created. An unknown slug is 400.

### Example

```typescript
import {
    AdminRolesApi,
    Configuration,
    AdminRolesCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let adminRolesCreateRequest: AdminRolesCreateRequest; //

const { status, data } = await apiInstance.adminRolesCreate(
    orgId,
    adminRolesCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminRolesCreateRequest** | **AdminRolesCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminRolesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Created role |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesDelete**
> MessageResponse adminRolesDelete()


### Example

```typescript
import {
    AdminRolesApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)

const { status, data } = await apiInstance.adminRolesDelete(
    orgId,
    roleId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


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

# **adminRolesGet**
> AdminRolesGetResponse adminRolesGet()


### Example

```typescript
import {
    AdminRolesApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)

const { status, data } = await apiInstance.adminRolesGet(
    orgId,
    roleId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


### Return type

**AdminRolesGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Role |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesGetPermissions**
> AdminRolesGetPermissionsResponse adminRolesGetPermissions()


### Example

```typescript
import {
    AdminRolesApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)

const { status, data } = await apiInstance.adminRolesGetPermissions(
    orgId,
    roleId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


### Return type

**AdminRolesGetPermissionsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Role permissions |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesGetUsers**
> AdminRolesGetUsersResponse adminRolesGetUsers()


### Example

```typescript
import {
    AdminRolesApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let page: number; //Page number. (optional) (default to 1)
let limit: number; //Users per page (1 to 100). (optional) (default to 25)

const { status, data } = await apiInstance.adminRolesGetUsers(
    orgId,
    roleId,
    page,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] | Page number. | (optional) defaults to 1|
| **limit** | [**number**] | Users per page (1 to 100). | (optional) defaults to 25|


### Return type

**AdminRolesGetUsersResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Role users |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesList**
> AdminRolesListResponse adminRolesList()


### Example

```typescript
import {
    AdminRolesApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let page: number; //Page number. (optional) (default to 1)
let limit: number; //Roles per page (1 to 100). (optional) (default to 25)
let search: string; //Roles whose name or slug contains this text (case-sensitive). (optional) (default to undefined)
let isSystem: boolean; //Only system roles (`true`) or only roles of the organization (`false`). (optional) (default to undefined)
let sortBy: 'name' | 'slug' | 'createdAt'; //Sort field. (optional) (default to 'name')
let sortDir: 'ASC' | 'DESC'; //Sort direction. (optional) (default to 'ASC')

const { status, data } = await apiInstance.adminRolesList(
    orgId,
    page,
    limit,
    search,
    isSystem,
    sortBy,
    sortDir
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] | Page number. | (optional) defaults to 1|
| **limit** | [**number**] | Roles per page (1 to 100). | (optional) defaults to 25|
| **search** | [**string**] | Roles whose name or slug contains this text (case-sensitive). | (optional) defaults to undefined|
| **isSystem** | [**boolean**] | Only system roles (&#x60;true&#x60;) or only roles of the organization (&#x60;false&#x60;). | (optional) defaults to undefined|
| **sortBy** | [**&#39;name&#39; | &#39;slug&#39; | &#39;createdAt&#39;**]**Array<&#39;name&#39; &#124; &#39;slug&#39; &#124; &#39;createdAt&#39;>** | Sort field. | (optional) defaults to 'name'|
| **sortDir** | [**&#39;ASC&#39; | &#39;DESC&#39;**]**Array<&#39;ASC&#39; &#124; &#39;DESC&#39;>** | Sort direction. | (optional) defaults to 'ASC'|


### Return type

**AdminRolesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Roles |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesRemovePermission**
> MessageResponse adminRolesRemovePermission()

Needs `roles.assign-permissions` and `roles.edit`.

### Example

```typescript
import {
    AdminRolesApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let permissionId: string; // (default to undefined)

const { status, data } = await apiInstance.adminRolesRemovePermission(
    orgId,
    roleId,
    permissionId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|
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
|**200** | Removed |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesRemoveUser**
> MessageResponse adminRolesRemoveUser()


### Example

```typescript
import {
    AdminRolesApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let userId: string; // (default to undefined)

const { status, data } = await apiInstance.adminRolesRemoveUser(
    orgId,
    roleId,
    userId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|
| **userId** | [**string**] |  | defaults to undefined|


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

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesUpdatePermissions**
> AdminRolesCreateResponse adminRolesUpdatePermissions(adminRolesUpdatePermissionsRequest)

Needs `roles.assign-permissions` and `roles.edit`. `permissions` is the full list of permission slugs that the role should grant. The whole list is judged before anything changes: an unknown slug is 400 (`Unknown permission: <slug>`), and a built-in permission that the role does not hold yet must be one that the caller holds, otherwise 403. The organization\'s own permissions need nothing more. Either refusal changes nothing. Built-in permissions on the role that the caller does not hold are kept, whether or not the list names them. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole change with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

### Example

```typescript
import {
    AdminRolesApi,
    Configuration,
    AdminRolesUpdatePermissionsRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let adminRolesUpdatePermissionsRequest: AdminRolesUpdatePermissionsRequest; //

const { status, data } = await apiInstance.adminRolesUpdatePermissions(
    orgId,
    roleId,
    adminRolesUpdatePermissionsRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminRolesUpdatePermissionsRequest** | **AdminRolesUpdatePermissionsRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


### Return type

**AdminRolesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated role |  -  |
|**400** | permissions is missing or not a list, names an unknown slug, or names a permission reserved for the platform |  -  |
|**403** | A new built-in permission that the caller does not hold, a system role, or too few admin seats for the holders that the role would make administrators (&#x60;plan_limit_reached&#x60;) |  -  |
|**404** | Role not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminRolesUpdate**
> AdminRolesCreateResponse patchAdminRolesUpdate(putAdminOrgRolesUpdateRequest)


### Example

```typescript
import {
    AdminRolesApi,
    Configuration,
    PutAdminOrgRolesUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let putAdminOrgRolesUpdateRequest: PutAdminOrgRolesUpdateRequest; //

const { status, data } = await apiInstance.patchAdminRolesUpdate(
    orgId,
    roleId,
    putAdminOrgRolesUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAdminOrgRolesUpdateRequest** | **PutAdminOrgRolesUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


### Return type

**AdminRolesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated role |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminRolesUpdate**
> AdminRolesCreateResponse putAdminRolesUpdate(putAdminOrgRolesUpdateRequest)


### Example

```typescript
import {
    AdminRolesApi,
    Configuration,
    PutAdminOrgRolesUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminRolesApi(configuration);

let orgId: string; // (default to undefined)
let roleId: string; // (default to undefined)
let putAdminOrgRolesUpdateRequest: PutAdminOrgRolesUpdateRequest; //

const { status, data } = await apiInstance.putAdminRolesUpdate(
    orgId,
    roleId,
    putAdminOrgRolesUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAdminOrgRolesUpdateRequest** | **PutAdminOrgRolesUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **roleId** | [**string**] |  | defaults to undefined|


### Return type

**AdminRolesCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Updated role |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

