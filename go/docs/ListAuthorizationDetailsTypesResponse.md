# ListAuthorizationDetailsTypesResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**[]AuthorizationDetailsType**](AuthorizationDetailsType.md) |  | [optional] 
**Meta** | Pointer to [**ListAuthorizationDetailsTypesResponseMeta**](ListAuthorizationDetailsTypesResponseMeta.md) |  | [optional] 
**Pagination** | Pointer to [**PaginationMeta**](PaginationMeta.md) |  | [optional] 

## Methods

### NewListAuthorizationDetailsTypesResponse

`func NewListAuthorizationDetailsTypesResponse() *ListAuthorizationDetailsTypesResponse`

NewListAuthorizationDetailsTypesResponse instantiates a new ListAuthorizationDetailsTypesResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewListAuthorizationDetailsTypesResponseWithDefaults

`func NewListAuthorizationDetailsTypesResponseWithDefaults() *ListAuthorizationDetailsTypesResponse`

NewListAuthorizationDetailsTypesResponseWithDefaults instantiates a new ListAuthorizationDetailsTypesResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *ListAuthorizationDetailsTypesResponse) GetData() []AuthorizationDetailsType`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *ListAuthorizationDetailsTypesResponse) GetDataOk() (*[]AuthorizationDetailsType, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *ListAuthorizationDetailsTypesResponse) SetData(v []AuthorizationDetailsType)`

SetData sets Data field to given value.

### HasData

`func (o *ListAuthorizationDetailsTypesResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetMeta

`func (o *ListAuthorizationDetailsTypesResponse) GetMeta() ListAuthorizationDetailsTypesResponseMeta`

GetMeta returns the Meta field if non-nil, zero value otherwise.

### GetMetaOk

`func (o *ListAuthorizationDetailsTypesResponse) GetMetaOk() (*ListAuthorizationDetailsTypesResponseMeta, bool)`

GetMetaOk returns a tuple with the Meta field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMeta

`func (o *ListAuthorizationDetailsTypesResponse) SetMeta(v ListAuthorizationDetailsTypesResponseMeta)`

SetMeta sets Meta field to given value.

### HasMeta

`func (o *ListAuthorizationDetailsTypesResponse) HasMeta() bool`

HasMeta returns a boolean if a field has been set.

### GetPagination

`func (o *ListAuthorizationDetailsTypesResponse) GetPagination() PaginationMeta`

GetPagination returns the Pagination field if non-nil, zero value otherwise.

### GetPaginationOk

`func (o *ListAuthorizationDetailsTypesResponse) GetPaginationOk() (*PaginationMeta, bool)`

GetPaginationOk returns a tuple with the Pagination field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPagination

`func (o *ListAuthorizationDetailsTypesResponse) SetPagination(v PaginationMeta)`

SetPagination sets Pagination field to given value.

### HasPagination

`func (o *ListAuthorizationDetailsTypesResponse) HasPagination() bool`

HasPagination returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


